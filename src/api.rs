use axum::{
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::Json,
};
use sea_orm::DatabaseConnection;
use serde_json::json;

use crate::error::AppError;
use crate::model::{
    Category, CreatePromptRequest, Prompt, SearchQuery, UpdatePromptRequest,
};
use crate::service::PromptService;

// Health check
pub async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "message": "Agent Prompt Web API is running"
    }))
}

// Frontend serving
pub async fn serve_frontend() -> Result<String, AppError> {
    Ok(include_str!("../static/index.html").to_string())
}

// List all prompts
pub async fn list_prompts(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<Vec<Prompt>>, AppError> {
    let service = PromptService::new(db);
    let prompts = service.list_prompts().await?;
    Ok(Json(prompts))
}

// Get a single prompt by ID
pub async fn get_prompt(
    Extension(db): Extension<DatabaseConnection>,
    Path(id): Path<i64>,
) -> Result<Json<Prompt>, AppError> {
    let service = PromptService::new(db);
    let prompt = service.get_prompt(id).await?;
    Ok(Json(prompt))
}

// Create a new prompt
pub async fn create_prompt(
    Extension(db): Extension<DatabaseConnection>,
    Json(req): Json<CreatePromptRequest>,
) -> Result<(StatusCode, Json<Prompt>), AppError> {
    let service = PromptService::new(db);
    let prompt = service.create_prompt(req).await?;
    Ok((StatusCode::CREATED, Json(prompt)))
}

// Update a prompt
pub async fn update_prompt(
    Extension(db): Extension<DatabaseConnection>,
    Path(id): Path<i64>,
    Json(req): Json<UpdatePromptRequest>,
) -> Result<Json<Prompt>, AppError> {
    let service = PromptService::new(db);
    let prompt = service.update_prompt(id, req).await?;
    Ok(Json(prompt))
}

// Delete a prompt
pub async fn delete_prompt(
    Extension(db): Extension<DatabaseConnection>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let service = PromptService::new(db);
    service.delete_prompt(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// Get prompts by category
pub async fn get_prompts_by_category(
    Extension(db): Extension<DatabaseConnection>,
    Path(category): Path<String>,
) -> Result<Json<Vec<Prompt>>, AppError> {
    let service = PromptService::new(db);
    let prompts = service.get_prompts_by_category(category).await?;
    Ok(Json(prompts))
}

// Search prompts
pub async fn search_prompts(
    Extension(db): Extension<DatabaseConnection>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<Prompt>>, AppError> {
    let service = PromptService::new(db);
    let prompts = service
        .search_prompts(query.q, query.category, query.tags, query.favorite_only)
        .await?;
    Ok(Json(prompts))
}

// Get all categories with counts
pub async fn list_categories(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<Vec<Category>>, AppError> {
    let service = PromptService::new(db);
    let categories = service.list_categories().await?;
    Ok(Json(categories))
}

// Toggle favorite status
pub async fn toggle_favorite(
    Extension(db): Extension<DatabaseConnection>,
    Path(id): Path<i64>,
) -> Result<Json<Prompt>, AppError> {
    let service = PromptService::new(db);
    let prompt = service.toggle_favorite(id).await?;
    Ok(Json(prompt))
}
