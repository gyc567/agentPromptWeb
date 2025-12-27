use std::net::SocketAddr;

use axum::routing::{get, post, put};
use axum::{Extension, Router};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use tower_http::cors::{CorsLayer, Any};
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::EnvFilter;

mod model;
mod api;
mod error;
mod service;

use api::*;
use error::AppError;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    let filter = EnvFilter::from_default_env()
        .add_directive("info".parse()?)
        .add_directive("tower_http=debug".parse()?);

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();

    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize database
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./prompts.db?mode=rwc".to_string());

    info!("Connecting to database at {}", db_url);

    let mut opt = ConnectOptions::new(db_url);
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(std::time::Duration::from_secs(8))
        .idle_timeout(std::time::Duration::from_secs(8));

    let db = Database::connect(opt).await?;

    // Run migrations
    run_migrations(&db).await?;

    info!("Database initialized");

    // Build the application
    let app = create_app(db);
    let addr = SocketAddr::from(([0, 0, 0, 0], 5000));

    info!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

pub fn create_app(db: DatabaseConnection) -> Router {
    Router::new()
        // Health check
        .route("/health", get(health_check))
        // MCP JSON-RPC endpoint
        .route("/mcp", post(mcp_handler))
        // Prompt routes
        .route("/api/prompts", get(list_prompts).post(create_prompt))
        .route("/api/prompts/:id", get(get_prompt).put(update_prompt).delete(delete_prompt))
        .route("/api/prompts/category/:category", get(get_prompts_by_category))
        .route("/api/prompts/search", get(search_prompts))
        .route("/api/prompts/:id/favorite", put(toggle_favorite))
        .route("/api/categories", get(list_categories))
        // Frontend
        .route("/", get(serve_frontend))
        .route("/*path", get(serve_frontend))
        .layer(Extension(db))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .layer(TraceLayer::new_for_http())
}

async fn run_migrations(db: &DatabaseConnection) -> Result<(), AppError> {
    use sea_orm::{ConnectionTrait, Statement};

    // Create prompts table
    let sql = r#"
        CREATE TABLE IF NOT EXISTS prompts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            category TEXT NOT NULL DEFAULT 'general',
            tags TEXT,
            is_favorite BOOLEAN NOT NULL DEFAULT 0,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
    "#;

    db.execute(Statement::from_string(
        db.get_database_backend(),
        sql.to_string(),
    ))
    .await?;

    // Create best practice prompts table
    let sql = r#"
        CREATE TABLE IF NOT EXISTS best_practice_prompts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT,
            raw_content TEXT NOT NULL,
            optimized_content TEXT,
            language TEXT,
            category TEXT,
            tags TEXT,
            source TEXT,
            status TEXT NOT NULL,
            raw_hash TEXT NOT NULL,
            idempotency_key TEXT,
            llm_model TEXT,
            llm_prompt_version TEXT,
            error_message TEXT,
            warnings TEXT,
            trace_id TEXT,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
    "#;

    db.execute(Statement::from_string(
        db.get_database_backend(),
        sql.to_string(),
    ))
    .await?;

    let sql = r#"
        CREATE INDEX IF NOT EXISTS idx_best_practice_prompts_raw_hash
        ON best_practice_prompts(raw_hash)
    "#;

    db.execute(Statement::from_string(
        db.get_database_backend(),
        sql.to_string(),
    ))
    .await?;

    let sql = r#"
        CREATE INDEX IF NOT EXISTS idx_best_practice_prompts_idempotency
        ON best_practice_prompts(idempotency_key)
    "#;

    db.execute(Statement::from_string(
        db.get_database_backend(),
        sql.to_string(),
    ))
    .await?;

    Ok(())
}
