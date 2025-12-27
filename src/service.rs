use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbErr, Statement, Value
};
use tracing::info;

use crate::error::AppError;
use crate::model::{CreatePromptRequest, Prompt, UpdatePromptRequest};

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
