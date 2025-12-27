use axum::{
    extract::{Extension, Path, Query},
    http::{HeaderMap, StatusCode},
    response::Json,
};
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;

use crate::error::AppError;
use crate::model::{
    BestPracticeSubmitRequest, Category, CreatePromptRequest, Prompt, SearchQuery,
    UpdatePromptRequest,
};
use crate::service::{BestPracticeService, PromptService};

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

#[derive(Debug, Deserialize)]
pub(crate) struct McpRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    id: Option<serde_json::Value>,
    method: String,
    params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct McpToolCallParams {
    name: String,
    arguments: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct McpTool {
    name: String,
    description: String,
    #[serde(rename = "inputSchema")]
    input_schema: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct McpToolListResult {
    tools: Vec<McpTool>,
}

#[derive(Debug, Serialize)]
struct McpToolContent {
    #[serde(rename = "type")]
    kind: String,
    text: String,
}

#[derive(Debug, Serialize)]
struct McpToolCallResult {
    content: Vec<McpToolContent>,
    #[serde(rename = "isError")]
    is_error: bool,
}

pub async fn mcp_handler(
    Extension(db): Extension<DatabaseConnection>,
    headers: HeaderMap,
    Json(req): Json<McpRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let id = req.id.clone().unwrap_or(serde_json::Value::Null);
    let method = req.method.as_str();

    if let Ok(expected_key) = env::var("MCP_API_KEY") {
        let expected_key = expected_key.trim();
        if !expected_key.is_empty() {
            let provided_key = headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok());
            if provided_key != Some(expected_key) {
                let response = jsonrpc_error(id, -32001, "Unauthorized");
                return (StatusCode::UNAUTHORIZED, Json(response));
            }
        }
    }

    let response = match method {
        "initialize" => jsonrpc_success(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "agent-prompt-web",
                    "version": "0.1.0"
                }
            }),
        ),
        "tools/list" => {
            let tool = McpTool {
                name: "best_practice.submit".to_string(),
                description: "Submit a best-practice prompt for LLM optimization.".to_string(),
                input_schema: best_practice_input_schema(),
            };
            jsonrpc_success(id, McpToolListResult { tools: vec![tool] })
        }
        "tools/call" => {
            let params = match req.params {
                Some(params) => params,
                None => {
                    return (StatusCode::OK, Json(jsonrpc_error(id, -32602, "Missing params")));
                }
            };

            let params: McpToolCallParams = match serde_json::from_value(params) {
                Ok(value) => value,
                Err(err) => {
                    return (
                        StatusCode::OK,
                        Json(jsonrpc_error(
                        id,
                        -32602,
                        &format!("Invalid params: {}", err),
                    )),
                    );
                }
            };

            if params.name != "best_practice.submit" {
                return (
                    StatusCode::OK,
                    Json(jsonrpc_error(id, -32601, "Tool not found")),
                );
            }

            let args: BestPracticeSubmitRequest = match serde_json::from_value(params.arguments) {
                Ok(value) => value,
                Err(err) => {
                    return (
                        StatusCode::OK,
                        Json(jsonrpc_error(
                        id,
                        -32602,
                        &format!("Invalid arguments: {}", err),
                    )),
                    );
                }
            };

            let service = BestPracticeService::new(db);
            match service.submit_best_practice(args).await {
                Ok(result) => {
                    let text = serde_json::to_string(&result)
                        .unwrap_or_else(|_| "{\"error\":\"serialization_failed\"}".to_string());
                    let response = McpToolCallResult {
                        content: vec![McpToolContent {
                            kind: "text".to_string(),
                            text,
                        }],
                        is_error: result.status != "ok",
                    };
                    jsonrpc_success(id, response)
                }
                Err(err) => jsonrpc_error(id, -32000, &err.to_string()),
            }
        }
        _ => jsonrpc_error(id, -32601, "Method not found"),
    };

    (StatusCode::OK, Json(response))
}

fn jsonrpc_success<T: Serialize>(id: serde_json::Value, result: T) -> serde_json::Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn jsonrpc_error(id: serde_json::Value, code: i64, message: &str) -> serde_json::Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}

fn best_practice_input_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["content"],
        "properties": {
            "title": { "type": "string", "maxLength": 200 },
            "content": { "type": "string", "minLength": 10, "maxLength": 8000 },
            "language": { "type": "string", "description": "e.g. zh, en" },
            "category": { "type": "string" },
            "tags": { "type": "array", "items": { "type": "string" } },
            "source": { "type": "string", "description": "caller/app id" },
            "idempotency_key": { "type": "string" }
        }
    })
}
