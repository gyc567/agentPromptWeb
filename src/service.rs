use sea_orm::{ConnectionTrait, DatabaseConnection, Statement, TransactionTrait, Value};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::env;
use std::time::{Duration, Instant};
use tracing::info;
use uuid::Uuid;

use crate::error::AppError;
use crate::model::{
    BestPracticeError, BestPracticeSubmitRequest, BestPracticeSubmitResponse, CreatePromptRequest,
    Prompt, UpdatePromptRequest,
};

#[derive(Clone)]
pub struct PromptService {
    db: DatabaseConnection,
}

impl PromptService {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn create_prompt(
        &self,
        req: CreatePromptRequest,
    ) -> Result<Prompt, AppError> {
        let category = req.category.unwrap_or_else(|| "general".to_string());
        let tags = req.tags.map(|t| t.join(","));

        let sql = r#"
            INSERT INTO prompts (title, content, category, tags)
            VALUES (?, ?, ?, ?)
        "#;

        let tags_value = match tags {
            Some(t) => Value::String(Some(Box::new(t))),
            None => Value::String(None),
        };

        self.db
            .execute(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                sql,
                vec![
                    req.title.into(),
                    req.content.into(),
                    category.into(),
                    tags_value,
                ],
            ))
            .await?;

        // 获取最后插入的ID
        let result = self.db
            .query_one(Statement::from_string(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT last_insert_rowid() as id".to_string(),
            ))
            .await?
            .ok_or_else(|| AppError::Internal("Failed to get inserted ID".to_string()))?;

        let id: i64 = result.try_get("", "id")?;

        self.get_prompt(id).await
    }

    pub async fn list_prompts(&self) -> Result<Vec<Prompt>, AppError> {
        let sql = "SELECT * FROM prompts ORDER BY updated_at DESC";

        let stmt = Statement::from_string(sea_orm::DatabaseBackend::Sqlite, sql.to_string());
        let rows = self.db.query_all(stmt).await?;

        let prompts: Vec<Prompt> = rows
            .into_iter()
            .map(|row| {
                let id: i64 = row.try_get("", "id").unwrap_or(0);
                let title: String = row.try_get("", "title").unwrap_or_default();
                let content: String = row.try_get("", "content").unwrap_or_default();
                let category: String = row.try_get("", "category").unwrap_or_else(|_| "general".to_string());
                let tags_str: Option<String> = row.try_get("", "tags").ok();
                let tags = tags_str.map(|s| s.split(',').map(|s| s.trim().to_string()).collect());
                let is_favorite: i32 = row.try_get("", "is_favorite").unwrap_or(0);
                let created_at: Option<String> = row.try_get("", "created_at").ok();
                let updated_at: Option<String> = row.try_get("", "updated_at").ok();

                Prompt {
                    id: Some(id),
                    title,
                    content,
                    category,
                    tags,
                    is_favorite: is_favorite != 0,
                    created_at,
                    updated_at,
                }
            })
            .collect();

        Ok(prompts)
    }

    pub async fn get_prompt(&self, id: i64) -> Result<Prompt, AppError> {
        let sql = "SELECT * FROM prompts WHERE id = ?";

        let stmt = Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            sql,
            vec![Value::String(Some(Box::new(id.to_string())))],
        );

        let rows = self.db.query_all(stmt).await?;

        let row = rows.into_iter().next().ok_or_else(|| {
            AppError::NotFound(format!("Prompt with id {} not found", id))
        })?;

        let id: i64 = row.try_get("", "id").unwrap_or(0);
        let title: String = row.try_get("", "title").unwrap_or_default();
        let content: String = row.try_get("", "content").unwrap_or_default();
        let category: String = row.try_get("", "category").unwrap_or_else(|_| "general".to_string());
        let tags_str: Option<String> = row.try_get("", "tags").ok();
        let tags = tags_str.map(|s| s.split(',').map(|s| s.trim().to_string()).collect());
        let is_favorite: i32 = row.try_get("", "is_favorite").unwrap_or(0);
        let created_at: Option<String> = row.try_get("", "created_at").ok();
        let updated_at: Option<String> = row.try_get("", "updated_at").ok();

        Ok(Prompt {
            id: Some(id),
            title,
            content,
            category,
            tags,
            is_favorite: is_favorite != 0,
            created_at,
            updated_at,
        })
    }

    pub async fn update_prompt(
        &self,
        id: i64,
        req: UpdatePromptRequest,
    ) -> Result<Prompt, AppError> {
        let existing = self.get_prompt(id).await?;

        let title = req.title.unwrap_or(existing.title);
        let content = req.content.unwrap_or(existing.content);
        let category = req.category.unwrap_or(existing.category);
        let req_tags = req.tags.clone();
        let tags = req_tags.as_ref().map(|t| t.join(","))
            .or_else(|| existing.tags.as_ref().map(|t| t.join(",")));
        let is_favorite = req.is_favorite.unwrap_or(existing.is_favorite);

        let sql = r#"
            UPDATE prompts
            SET title = ?, content = ?, category = ?, tags = ?, is_favorite = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ?
        "#;

        let tags_value = match tags {
            Some(t) => Value::String(Some(Box::new(t))),
            None => Value::String(None),
        };

        self.db
            .execute(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                sql,
                vec![
                    title.clone().into(),
                    content.clone().into(),
                    category.clone().into(),
                    tags_value,
                    (if is_favorite { 1i32 } else { 0i32 }).into(),
                    id.into(),
                ],
            ))
            .await?;

        Ok(Prompt {
            title,
            content,
            category,
            tags: req_tags,
            is_favorite,
            created_at: existing.created_at,
            updated_at: None,
            id: Some(id),
        })
    }

    pub async fn delete_prompt(&self, id: i64) -> Result<(), AppError> {
        let sql = "DELETE FROM prompts WHERE id = ?";

        let result = self.db
            .execute(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                sql,
                vec![Value::String(Some(Box::new(id.to_string())))],
            ))
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Prompt with id {} not found", id)));
        }

        Ok(())
    }

    pub async fn search_prompts(
        &self,
        query: Option<String>,
        category: Option<String>,
        tags: Option<Vec<String>>,
        favorite_only: Option<bool>,
    ) -> Result<Vec<Prompt>, AppError> {
        let mut conditions = vec![];
        let mut params: Vec<sea_orm::Value> = vec![];

        if let Some(q) = query {
            conditions.push("(title LIKE ? OR content LIKE ?)");
            params.push(format!("%{}%", q.clone()).into());
            params.push(format!("%{}%", q).into());
        }

        if let Some(cat) = category {
            conditions.push("category = ?");
            params.push(cat.into());
        }

        if let Some(tags) = tags {
            for tag in tags {
                conditions.push("tags LIKE ?");
                params.push(format!("%{}%", tag).into());
            }
        }

        if let Some(true) = favorite_only {
            conditions.push("is_favorite = 1");
        }

        let where_clause = if conditions.is_empty() {
            "".to_string()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let sql = format!("SELECT * FROM prompts {} ORDER BY updated_at DESC", where_clause);

        let stmt = if params.is_empty() {
            Statement::from_string(sea_orm::DatabaseBackend::Sqlite, sql)
        } else {
            Statement::from_sql_and_values(sea_orm::DatabaseBackend::Sqlite, sql, params)
        };

        let rows = self.db.query_all(stmt).await?;

        let prompts: Vec<Prompt> = rows
            .into_iter()
            .map(|row| {
                let id: i64 = row.try_get("", "id").unwrap_or(0);
                let title: String = row.try_get("", "title").unwrap_or_default();
                let content: String = row.try_get("", "content").unwrap_or_default();
                let category: String = row.try_get("", "category").unwrap_or_else(|_| "general".to_string());
                let tags_str: Option<String> = row.try_get("", "tags").ok();
                let tags = tags_str.map(|s| s.split(',').map(|s| s.trim().to_string()).collect());
                let is_favorite: i32 = row.try_get("", "is_favorite").unwrap_or(0);
                let created_at: Option<String> = row.try_get("", "created_at").ok();
                let updated_at: Option<String> = row.try_get("", "updated_at").ok();

                Prompt {
                    id: Some(id),
                    title,
                    content,
                    category,
                    tags,
                    is_favorite: is_favorite != 0,
                    created_at,
                    updated_at,
                }
            })
            .collect();

        Ok(prompts)
    }

    pub async fn get_prompts_by_category(&self, category: String) -> Result<Vec<Prompt>, AppError> {
        let sql = "SELECT * FROM prompts WHERE category = ? ORDER BY updated_at DESC";

        let stmt = Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            sql,
            vec![Value::String(Some(Box::new(category)))],
        );

        let rows = self.db.query_all(stmt).await?;

        let prompts: Vec<Prompt> = rows
            .into_iter()
            .map(|row| {
                let id: i64 = row.try_get("", "id").unwrap_or(0);
                let title: String = row.try_get("", "title").unwrap_or_default();
                let content: String = row.try_get("", "content").unwrap_or_default();
                let category: String = row.try_get("", "category").unwrap_or_else(|_| "general".to_string());
                let tags_str: Option<String> = row.try_get("", "tags").ok();
                let tags = tags_str.map(|s| s.split(',').map(|s| s.trim().to_string()).collect());
                let is_favorite: i32 = row.try_get("", "is_favorite").unwrap_or(0);
                let created_at: Option<String> = row.try_get("", "created_at").ok();
                let updated_at: Option<String> = row.try_get("", "updated_at").ok();

                Prompt {
                    id: Some(id),
                    title,
                    content,
                    category,
                    tags,
                    is_favorite: is_favorite != 0,
                    created_at,
                    updated_at,
                }
            })
            .collect();

        Ok(prompts)
    }

    pub async fn list_categories(&self) -> Result<Vec<crate::model::Category>, AppError> {
        let sql = r#"
            SELECT
                category,
                COUNT(*) as count,
                GROUP_CONCAT(DISTINCT tags) as all_tags
            FROM prompts
            GROUP BY category
            ORDER BY category
        "#;

        let stmt = Statement::from_string(sea_orm::DatabaseBackend::Sqlite, sql.to_string());
        let rows = self.db.query_all(stmt).await?;

        let categories: Vec<crate::model::Category> = rows
            .into_iter()
            .map(|row| {
                let name: String = row.try_get("", "category").unwrap_or_default();
                let count: i64 = row.try_get("", "count").unwrap_or(0);
                let tags_str: Option<String> = row.try_get("", "all_tags").ok();
                let tags = tags_str
                    .map(|s| {
                        s.split(',')
                            .flat_map(|tag| tag.split(','))
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect::<std::collections::HashSet<_>>()
                            .into_iter()
                            .collect()
                    })
                    .unwrap_or_default();

                crate::model::Category {
                    name,
                    count,
                    tags,
                }
            })
            .collect();

        Ok(categories)
    }

    pub async fn toggle_favorite(&self, id: i64) -> Result<Prompt, AppError> {
        let sql = "UPDATE prompts SET is_favorite = NOT is_favorite, updated_at = CURRENT_TIMESTAMP WHERE id = ?";

        self.db
            .execute(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                sql,
                vec![Value::String(Some(Box::new(id.to_string())))],
            ))
            .await?;

        self.get_prompt(id).await
    }
}

#[derive(Clone)]
pub struct BestPracticeService {
    db: DatabaseConnection,
}

impl BestPracticeService {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn submit_best_practice(
        &self,
        req: BestPracticeSubmitRequest,
    ) -> Result<BestPracticeSubmitResponse, AppError> {
        let trace_id = Uuid::new_v4().to_string();
        let content = req.content.trim().to_string();
        let raw_hash = hash_content(&content);

        if let Some(error) = validate_content(&content) {
            return self
                .insert_failed_record(req, content, raw_hash, trace_id, error, None)
                .await;
        }

        if let Some(error) = detect_blocking_sensitive_content(&content) {
            return self
                .insert_failed_record(req, content, raw_hash, trace_id, error, None)
                .await;
        }

        if let Some(response) = self
            .find_existing_by_idempotency(&req, &trace_id)
            .await?
        {
            return Ok(response);
        }

        if let Some(response) = self.find_existing_by_hash(&raw_hash, &trace_id).await? {
            return Ok(response);
        }

        let warnings = detect_sensitive_warnings(&content);
        let llm_result = optimize_prompt(&content, &trace_id).await;

        let (status, optimized_content, model, error) = match llm_result {
            Ok(result) => (
                "ok".to_string(),
                Some(result.optimized_content),
                Some(result.model),
                None,
            ),
            Err(message) => (
                "failed".to_string(),
                None,
                None,
                Some(BestPracticeError {
                    code: "llm_error".to_string(),
                    message,
                }),
            ),
        };

        let prompt_version = llm_prompt_version();

        let id = self
            .insert_best_practice_record(
                &req,
                &content,
                optimized_content.as_deref(),
                &status,
                &raw_hash,
                model.as_deref(),
                Some(&prompt_version),
                error.as_ref().map(|e| e.message.as_str()),
                warnings.as_ref(),
                &trace_id,
            )
            .await?;

        Ok(BestPracticeSubmitResponse {
            id,
            optimized_content,
            status,
            warnings,
            raw_hash,
            model,
            trace_id,
            error,
        })
    }

    async fn find_existing_by_idempotency(
        &self,
        req: &BestPracticeSubmitRequest,
        trace_id: &str,
    ) -> Result<Option<BestPracticeSubmitResponse>, AppError> {
        let idempotency_key = req
            .idempotency_key
            .as_ref()
            .map(|key| key.trim())
            .filter(|key| !key.is_empty());

        let idempotency_key = match idempotency_key {
            Some(key) => key,
            None => return Ok(None),
        };

        let mut sql = "SELECT * FROM best_practice_prompts WHERE idempotency_key = ?".to_string();
        let mut params = vec![Value::String(Some(Box::new(idempotency_key.to_string())))];

        if let Some(source) = req.source.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty())
        {
            sql.push_str(" AND source = ?");
            params.push(Value::String(Some(Box::new(source.to_string()))));
        }

        sql.push_str(" ORDER BY id DESC LIMIT 1");

        let stmt = Statement::from_sql_and_values(sea_orm::DatabaseBackend::Sqlite, sql, params);
        let row = self.db.query_one(stmt).await?;

        let row = match row {
            Some(row) => row,
            None => return Ok(None),
        };

        let id: i64 = row.try_get("", "id").unwrap_or(0);
        self.touch_trace_id(id, trace_id).await?;
        Ok(Some(row_to_submit_response(&row, trace_id)))
    }

    async fn find_existing_by_hash(
        &self,
        raw_hash: &str,
        trace_id: &str,
    ) -> Result<Option<BestPracticeSubmitResponse>, AppError> {
        let stmt = Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            "SELECT * FROM best_practice_prompts WHERE raw_hash = ? ORDER BY id DESC LIMIT 1",
            vec![Value::String(Some(Box::new(raw_hash.to_string())))],
        );

        let row = self.db.query_one(stmt).await?;
        let row = match row {
            Some(row) => row,
            None => return Ok(None),
        };

        let status: String = row
            .try_get("", "status")
            .unwrap_or_else(|_| "failed".to_string());
        if status != "ok" {
            return Ok(None);
        }

        let id: i64 = row.try_get("", "id").unwrap_or(0);
        self.touch_trace_id(id, trace_id).await?;
        Ok(Some(row_to_submit_response(&row, trace_id)))
    }

    async fn touch_trace_id(&self, id: i64, trace_id: &str) -> Result<(), AppError> {
        let sql = r#"
            UPDATE best_practice_prompts
            SET trace_id = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ?
        "#;

        self.db
            .execute(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                sql,
                vec![
                    Value::String(Some(Box::new(trace_id.to_string()))),
                    id.into(),
                ],
            ))
            .await?;

        Ok(())
    }

    async fn insert_failed_record(
        &self,
        req: BestPracticeSubmitRequest,
        content: String,
        raw_hash: String,
        trace_id: String,
        error: BestPracticeError,
        warnings: Option<Vec<String>>,
    ) -> Result<BestPracticeSubmitResponse, AppError> {
        let prompt_version = llm_prompt_version();

        let id = self
            .insert_best_practice_record(
                &req,
                &content,
                None,
                "failed",
                &raw_hash,
                None,
                Some(&prompt_version),
                Some(&error.message),
                warnings.as_ref(),
                &trace_id,
            )
            .await?;

        Ok(BestPracticeSubmitResponse {
            id,
            optimized_content: None,
            status: "failed".to_string(),
            warnings,
            raw_hash,
            model: None,
            trace_id,
            error: Some(error),
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn insert_best_practice_record(
        &self,
        req: &BestPracticeSubmitRequest,
        content: &str,
        optimized_content: Option<&str>,
        status: &str,
        raw_hash: &str,
        model: Option<&str>,
        prompt_version: Option<&str>,
        error_message: Option<&str>,
        warnings: Option<&Vec<String>>,
        trace_id: &str,
    ) -> Result<i64, AppError> {
        let tags = req.tags.as_ref().map(|t| t.join(","));
        let warnings_json = warnings
            .and_then(|items| serde_json::to_string(items).ok());

        let sql = r#"
            INSERT INTO best_practice_prompts (
                title,
                raw_content,
                optimized_content,
                language,
                category,
                tags,
                source,
                status,
                raw_hash,
                idempotency_key,
                llm_model,
                llm_prompt_version,
                error_message,
                warnings,
                trace_id
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#;

        let txn = self.db.begin().await?;

        txn.execute(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            sql,
            vec![
                opt_string_value(req.title.clone()),
                Value::String(Some(Box::new(content.to_string()))),
                opt_string_value(optimized_content.map(|s| s.to_string())),
                opt_string_value(req.language.clone()),
                opt_string_value(req.category.clone()),
                opt_string_value(tags),
                opt_string_value(req.source.clone()),
                Value::String(Some(Box::new(status.to_string()))),
                Value::String(Some(Box::new(raw_hash.to_string()))),
                opt_string_value(req.idempotency_key.clone()),
                opt_string_value(model.map(|s| s.to_string())),
                opt_string_value(prompt_version.map(|s| s.to_string())),
                opt_string_value(error_message.map(|s| s.to_string())),
                opt_string_value(warnings_json),
                Value::String(Some(Box::new(trace_id.to_string()))),
            ],
        ))
        .await?;

        let result = txn
            .query_one(Statement::from_string(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT last_insert_rowid() as id".to_string(),
            ))
            .await?
            .ok_or_else(|| AppError::Internal("Failed to get inserted ID".to_string()))?;

        txn.commit().await?;

        let id: i64 = result.try_get("", "id")?;
        Ok(id)
    }
}

fn row_to_submit_response(
    row: &sea_orm::QueryResult,
    trace_id: &str,
) -> BestPracticeSubmitResponse {
    let id: i64 = row.try_get("", "id").unwrap_or(0);
    let optimized_content: Option<String> = row.try_get("", "optimized_content").ok();
    let status: String = row
        .try_get("", "status")
        .unwrap_or_else(|_| "failed".to_string());
    let raw_hash: String = row.try_get("", "raw_hash").unwrap_or_default();
    let warnings_json: Option<String> = row.try_get("", "warnings").ok();
    let warnings = warnings_json
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok());
    let model: Option<String> = row.try_get("", "llm_model").ok();
    let error_message: Option<String> = row.try_get("", "error_message").ok();
    let error = error_message.map(|message| BestPracticeError {
        code: "stored_error".to_string(),
        message,
    });

    BestPracticeSubmitResponse {
        id,
        optimized_content,
        status,
        warnings,
        raw_hash,
        model,
        trace_id: trace_id.to_string(),
        error,
    }
}

fn opt_string_value(value: Option<String>) -> Value {
    match value {
        Some(value) => Value::String(Some(Box::new(value))),
        None => Value::String(None),
    }
}

fn validate_content(content: &str) -> Option<BestPracticeError> {
    let len = content.chars().count();
    if len < 10 {
        return Some(BestPracticeError {
            code: "validation_error".to_string(),
            message: "content is too short".to_string(),
        });
    }
    if len > 8000 {
        return Some(BestPracticeError {
            code: "validation_error".to_string(),
            message: "content is too long".to_string(),
        });
    }
    None
}

fn detect_blocking_sensitive_content(content: &str) -> Option<BestPracticeError> {
    let upper = content.to_uppercase();
    let patterns = [
        "-----BEGIN PRIVATE KEY-----",
        "AKIA",
        "SECRET_KEY",
        "API_KEY=",
        "PASSWORD=",
        "PRIVATE_KEY",
    ];

    if patterns.iter().any(|pattern| upper.contains(pattern)) {
        return Some(BestPracticeError {
            code: "sensitive_content".to_string(),
            message: "sensitive content detected; request refused".to_string(),
        });
    }

    None
}

fn detect_sensitive_warnings(content: &str) -> Option<Vec<String>> {
    let lower = content.to_lowercase();
    let keywords = ["password", "secret", "token", "api key"];
    let mut warnings = Vec::new();

    if keywords.iter().any(|keyword| lower.contains(keyword)) {
        warnings.push("possible sensitive content detected".to_string());
    }

    if warnings.is_empty() {
        None
    } else {
        Some(warnings)
    }
}

fn hash_content(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let hash = hasher.finalize();
    format!("{:x}", hash)
}

fn llm_prompt_version() -> String {
    env::var("LLM_PROMPT_VERSION").unwrap_or_else(|_| "v1".to_string())
}

struct LlmResult {
    optimized_content: String,
    model: String,
}

async fn optimize_prompt(content: &str, trace_id: &str) -> Result<LlmResult, String> {
    let mode = env::var("LLM_MODE").unwrap_or_default();
    if mode.eq_ignore_ascii_case("mock") {
        return Ok(LlmResult {
            optimized_content: format!("Optimized prompt:\n{}", content),
            model: "mock".to_string(),
        });
    }

    let api_key = env::var("LLM_API_KEY")
        .or_else(|_| env::var("OPENAI_API_KEY"))
        .map_err(|_| "LLM API key not configured".to_string())?;

    let base_url = env::var("LLM_BASE_URL")
        .or_else(|_| env::var("OPENAI_BASE_URL"))
        .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());

    let model = env::var("LLM_MODEL")
        .or_else(|_| env::var("OPENAI_MODEL"))
        .unwrap_or_else(|_| "gpt-4o-mini".to_string());

    let timeout_secs = env::var("LLM_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(8);

    let prompt_version = llm_prompt_version();
    let system_prompt = format!(
        "You are a prompt optimization assistant (version {}). Improve clarity, structure, and actionability without changing intent. Preserve the original language. Return only the optimized prompt.",
        prompt_version
    );

    let user_prompt = format!(
        "Optimize the following best-practice prompt:\n\n{}",
        content
    );

    let payload = json!({
        "model": model,
        "temperature": 0.2,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|err| format!("LLM client error: {}", err))?;

    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let start = Instant::now();
    let response = client
        .post(url)
        .bearer_auth(api_key)
        .json(&payload)
        .send()
        .await
        .map_err(|err| format!("LLM request error: {}", err))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|err| format!("LLM response error: {}", err))?;

    if !status.is_success() {
        return Err(format!("LLM request failed: {} {}", status, body));
    }

    let parsed: OpenAiChatResponse =
        serde_json::from_str(&body).map_err(|err| format!("LLM parse error: {}", err))?;
    let optimized = parsed
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "LLM returned empty content".to_string())?;

    let latency_ms = start.elapsed().as_millis();
    info!(
        "llm_request_complete trace_id={} model={} latency_ms={}",
        trace_id, model, latency_ms
    );

    Ok(LlmResult {
        optimized_content: optimized,
        model,
    })
}

#[derive(Deserialize)]
struct OpenAiChatResponse {
    choices: Vec<OpenAiChatChoice>,
}

#[derive(Deserialize)]
struct OpenAiChatChoice {
    message: OpenAiChatMessage,
}

#[derive(Deserialize)]
struct OpenAiChatMessage {
    content: Option<String>,
}
