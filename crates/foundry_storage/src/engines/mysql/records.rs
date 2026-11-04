use crate::entities::ModelRecordEntity;
use crate::orm::{Dialect, OrmInsert, OrmSelect, OrmUpdate, bind_mysql_query, bind_mysql_query_as};
use crate::traits::{RecordQuery, RecordStoreEngine};
use async_trait::async_trait;
use foundry_core::error::{AppError, AppResult};
use foundry_core::response::PaginatedData;
use serde_json::Value;
use sqlx::MySqlPool;

pub struct MySqlRecordEngine {
    pool: MySqlPool,
}

impl MySqlRecordEngine {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    async fn resolve_model_id(&self, system_slug: &str, model_slug: &str) -> AppResult<i64> {
        let (sql, binds) = OrmSelect::from_table("models")
            .column("id")
            .where_eq("system_id", system_slug)
            .where_eq("slug", model_slug)
            .where_null("deleted_at")
            .to_sql(Dialect::MySql);

        let query = bind_mysql_query_as(
            sqlx::query_as::<_, (i64,)>(sqlx::AssertSqlSafe(sql.as_str())),
            binds,
        );
        let row: Option<(i64,)> = query
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to resolve model ID: {}", e)))?;

        row.map(|r| r.0).ok_or_else(|| {
            AppError::NotFound(format!(
                "Model '{}' not found in system '{}'",
                model_slug, system_slug
            ))
        })
    }
}

#[async_trait]
impl RecordStoreEngine for MySqlRecordEngine {
    async fn list(
        &self,
        system_slug: &str,
        model_slug: &str,
        query: RecordQuery,
    ) -> AppResult<PaginatedData<ModelRecordEntity>> {
        let model_id = self.resolve_model_id(system_slug, model_slug).await?;

        let page = query.page.unwrap_or(1).max(1);
        let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
        let offset = (page - 1) * page_size;

        // 1. Total count query on covering index via ORM
        let (count_sql, count_binds) = OrmSelect::from_table("model_records")
            .count()
            .where_eq("model_id", model_id)
            .where_null("deleted_at")
            .to_sql(Dialect::MySql);

        let count_query = bind_mysql_query_as(
            sqlx::query_as::<_, (i64,)>(sqlx::AssertSqlSafe(count_sql.as_str())),
            count_binds,
        );
        let total_row = count_query
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::Database(format!("Count query failed: {}", e)))?;

        let total = total_row.0 as u64;

        // 2. Select paginated records via ORM
        let mut select_builder = OrmSelect::from_table("model_records")
            .columns(&[
                "id",
                "system_id",
                "model_slug",
                "sort",
                "data",
                "created_at",
                "updated_at",
                "deleted_at",
            ])
            .where_eq("model_id", model_id)
            .where_null("deleted_at");

        let sort_order = query
            .sort_order
            .as_deref()
            .unwrap_or("asc")
            .to_ascii_lowercase();

        select_builder = match query.sort_by.as_deref() {
            Some("id") => {
                if sort_order == "desc" {
                    select_builder.order_by_desc("id")
                } else {
                    select_builder.order_by_asc("id")
                }
            }
            Some("created_at") => {
                if sort_order == "asc" {
                    select_builder
                        .order_by_asc("created_at")
                        .order_by_desc("id")
                } else {
                    select_builder
                        .order_by_desc("created_at")
                        .order_by_desc("id")
                }
            }
            Some("updated_at") => {
                if sort_order == "asc" {
                    select_builder
                        .order_by_asc("updated_at")
                        .order_by_desc("id")
                } else {
                    select_builder
                        .order_by_desc("updated_at")
                        .order_by_desc("id")
                }
            }
            Some("sort") => {
                if sort_order == "desc" {
                    select_builder.order_by_desc("sort").order_by_desc("id")
                } else {
                    select_builder.order_by_asc("sort").order_by_desc("id")
                }
            }
            _ => {
                // Default: sort ASC, id DESC
                select_builder.order_by_asc("sort").order_by_desc("id")
            }
        };

        let (select_sql, select_binds) = select_builder
            .limit(page_size as i64)
            .offset(offset as i64)
            .to_sql(Dialect::MySql);

        let select_query = bind_mysql_query_as(
            sqlx::query_as::<_, ModelRecordEntity>(sqlx::AssertSqlSafe(select_sql.as_str())),
            select_binds,
        );
        let records = select_query
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::Database(format!("Fetch records failed: {}", e)))?;

        Ok(PaginatedData::new(records, page, page_size, total))
    }

    async fn get_by_id(
        &self,
        system_slug: &str,
        model_slug: &str,
        id: i64,
    ) -> AppResult<ModelRecordEntity> {
        let (sql, binds) = OrmSelect::from_table("model_records")
            .columns(&[
                "id",
                "system_id",
                "model_slug",
                "sort",
                "data",
                "created_at",
                "updated_at",
                "deleted_at",
            ])
            .where_eq("id", id)
            .where_eq("system_id", system_slug)
            .where_eq("model_slug", model_slug)
            .where_null("deleted_at")
            .to_sql(Dialect::MySql);

        let query = bind_mysql_query_as(
            sqlx::query_as::<_, ModelRecordEntity>(sqlx::AssertSqlSafe(sql.as_str())),
            binds,
        );
        let record = query
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::Database(format!("Get record failed: {}", e)))?
            .ok_or_else(|| AppError::NotFound(format!("Record #{} not found", id)))?;

        Ok(record)
    }

    async fn create_with_sort(
        &self,
        system_slug: &str,
        model_slug: &str,
        sort: u8,
        data: Value,
    ) -> AppResult<ModelRecordEntity> {
        let model_id = self.resolve_model_id(system_slug, model_slug).await?;

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(format!("Failed to begin transaction: {}", e)))?;

        let (sql, binds) = OrmInsert::into_table("model_records")
            .value("model_id", model_id)
            .value("system_id", system_slug)
            .value("model_slug", model_slug)
            .value("sort", sort)
            .value("data", data)
            .to_sql(Dialect::MySql);

        let query = bind_mysql_query(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), binds);
        let res = query
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(format!("Create record failed: {}", e)))?;

        let inserted_id = res.last_insert_id() as i64;

        let (fetch_sql, fetch_binds) = OrmSelect::from_table("model_records")
            .columns(&[
                "id",
                "system_id",
                "model_slug",
                "sort",
                "data",
                "created_at",
                "updated_at",
                "deleted_at",
            ])
            .where_eq("id", inserted_id)
            .to_sql(Dialect::MySql);

        let fetch_query = bind_mysql_query_as(
            sqlx::query_as::<_, ModelRecordEntity>(sqlx::AssertSqlSafe(fetch_sql.as_str())),
            fetch_binds,
        );
        let record = fetch_query
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch created record: {}", e)))?;

        tx.commit()
            .await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

        Ok(record)
    }

    async fn create(
        &self,
        system_slug: &str,
        model_slug: &str,
        data: Value,
    ) -> AppResult<ModelRecordEntity> {
        let sort = data
            .get("sort")
            .and_then(|v| {
                if let Some(n) = v.as_u64() {
                    Some(n.min(255) as u8)
                } else if let Some(s) = v.as_str() {
                    s.trim().parse::<u8>().ok()
                } else {
                    None
                }
            })
            .unwrap_or(255);
        self.create_with_sort(system_slug, model_slug, sort, data)
            .await
    }

    async fn update_with_sort(
        &self,
        system_slug: &str,
        model_slug: &str,
        id: i64,
        sort: Option<u8>,
        data: Value,
    ) -> AppResult<ModelRecordEntity> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(format!("Failed to begin transaction: {}", e)))?;

        let mut update_builder = OrmUpdate::table("model_records").set("data", data);
        if let Some(s) = sort {
            update_builder = update_builder.set("sort", s);
        }
        let update_builder = update_builder.set_now("updated_at");

        let (sql, binds) = update_builder
            .where_eq("id", id)
            .where_eq("system_id", system_slug)
            .where_eq("model_slug", model_slug)
            .where_null("deleted_at")
            .to_sql(Dialect::MySql);

        let query = bind_mysql_query(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), binds);
        let res = query
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(format!("Update record failed: {}", e)))?;

        if res.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Record #{} not found", id)));
        }

        let (fetch_sql, fetch_binds) = OrmSelect::from_table("model_records")
            .columns(&[
                "id",
                "system_id",
                "model_slug",
                "sort",
                "data",
                "created_at",
                "updated_at",
                "deleted_at",
            ])
            .where_eq("id", id)
            .to_sql(Dialect::MySql);

        let fetch_query = bind_mysql_query_as(
            sqlx::query_as::<_, ModelRecordEntity>(sqlx::AssertSqlSafe(fetch_sql.as_str())),
            fetch_binds,
        );
        let record = fetch_query
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch updated record: {}", e)))?;

        tx.commit()
            .await
            .map_err(|e| AppError::Database(format!("Failed to commit transaction: {}", e)))?;

        Ok(record)
    }

    async fn update(
        &self,
        system_slug: &str,
        model_slug: &str,
        id: i64,
        data: Value,
    ) -> AppResult<ModelRecordEntity> {
        let sort = data.get("sort").and_then(|v| {
            if let Some(n) = v.as_u64() {
                Some(n.min(255) as u8)
            } else if let Some(s) = v.as_str() {
                s.trim().parse::<u8>().ok()
            } else {
                None
            }
        });
        self.update_with_sort(system_slug, model_slug, id, sort, data)
            .await
    }

    async fn delete(&self, system_slug: &str, model_slug: &str, id: i64) -> AppResult<()> {
        let (sql, binds) = OrmUpdate::table("model_records")
            .set_now("deleted_at")
            .where_eq("id", id)
            .where_eq("system_id", system_slug)
            .where_eq("model_slug", model_slug)
            .where_null("deleted_at")
            .to_sql(Dialect::MySql);

        let query = bind_mysql_query(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), binds);
        let res = query
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::Database(format!("Delete record failed: {}", e)))?;

        if res.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Record #{} not found", id)));
        }

        Ok(())
    }
}
