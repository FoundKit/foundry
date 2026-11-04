use crate::engines::mongodb::counters::next_id;
use crate::entities::ModelRecordEntity;
use crate::traits::{RecordQuery, RecordStoreEngine};
use async_trait::async_trait;
use chrono::Utc;
use foundry_core::error::{AppError, AppResult};
use foundry_core::response::PaginatedData;
use mongodb::Database;
use mongodb::bson::doc;
use serde_json::Value;

pub struct MongoRecordEngine {
    db: Database,
}

impl MongoRecordEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    async fn resolve_model_id(&self, system_slug: &str, model_slug: &str) -> AppResult<i64> {
        let coll = self.db.collection::<mongodb::bson::Document>("models");
        let filter = doc! {
            "system_id": system_slug,
            "slug": model_slug,
            "deleted_at": null,
        };
        let doc = coll
            .find_one(filter)
            .await
            .map_err(|e| AppError::Database(format!("Failed to resolve model ID: {}", e)))?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Model '{}' not found in system '{}'",
                    model_slug, system_slug
                ))
            })?;

        doc.get_i64("id")
            .map_err(|e| AppError::Database(format!("Invalid model ID in document: {}", e)))
    }
}

#[async_trait]
impl RecordStoreEngine for MongoRecordEngine {
    async fn list(
        &self,
        system_slug: &str,
        model_slug: &str,
        query: RecordQuery,
    ) -> AppResult<PaginatedData<ModelRecordEntity>> {
        let model_id = self.resolve_model_id(system_slug, model_slug).await?;
        let coll = self
            .db
            .collection::<mongodb::bson::Document>("model_records");

        let filter = doc! {
            "model_id": model_id,
            "deleted_at": null,
        };

        let total = coll
            .count_documents(filter.clone())
            .await
            .map_err(|e| AppError::Database(format!("Count query failed: {}", e)))?;

        let page = query.page.unwrap_or(1).max(1);
        let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
        let skip = (page - 1) * page_size;

        let sort_order = query
            .sort_order
            .as_deref()
            .unwrap_or("asc")
            .to_ascii_lowercase();
        let sort_doc = match query.sort_by.as_deref() {
            Some("id") => {
                if sort_order == "desc" {
                    doc! { "id": -1 }
                } else {
                    doc! { "id": 1 }
                }
            }
            Some("created_at") => {
                if sort_order == "asc" {
                    doc! { "created_at": 1, "id": -1 }
                } else {
                    doc! { "created_at": -1, "id": -1 }
                }
            }
            Some("updated_at") => {
                if sort_order == "asc" {
                    doc! { "updated_at": 1, "id": -1 }
                } else {
                    doc! { "updated_at": -1, "id": -1 }
                }
            }
            Some("sort") => {
                if sort_order == "desc" {
                    doc! { "sort": -1, "id": -1 }
                } else {
                    doc! { "sort": 1, "id": -1 }
                }
            }
            _ => {
                // Default: sort ASC, id DESC
                doc! { "sort": 1, "id": -1 }
            }
        };

        let find_options = mongodb::options::FindOptions::builder()
            .sort(sort_doc)
            .skip(skip)
            .limit(page_size as i64)
            .build();

        let mut cursor = coll
            .find(filter)
            .with_options(find_options)
            .await
            .map_err(|e| AppError::Database(format!("Fetch records failed: {}", e)))?;

        let mut records = Vec::new();
        while cursor
            .advance()
            .await
            .map_err(|e| AppError::Database(format!("Cursor error: {}", e)))?
        {
            let doc = cursor
                .deserialize_current()
                .map_err(|e| AppError::Database(format!("Failed to deserialize record: {}", e)))?;
            let record: ModelRecordEntity = mongodb::bson::from_document(doc)
                .map_err(|e| AppError::Database(format!("Record mapping error: {}", e)))?;
            records.push(record);
        }

        Ok(PaginatedData::new(records, page, page_size, total))
    }

    async fn get_by_id(
        &self,
        system_slug: &str,
        model_slug: &str,
        id: i64,
    ) -> AppResult<ModelRecordEntity> {
        let coll = self
            .db
            .collection::<mongodb::bson::Document>("model_records");
        let filter = doc! {
            "id": id,
            "system_id": system_slug,
            "model_slug": model_slug,
            "deleted_at": null,
        };

        let doc = coll
            .find_one(filter)
            .await
            .map_err(|e| AppError::Database(format!("Get record failed: {}", e)))?
            .ok_or_else(|| AppError::NotFound(format!("Record #{} not found", id)))?;

        mongodb::bson::from_document(doc)
            .map_err(|e| AppError::Database(format!("Record mapping error: {}", e)))
    }

    async fn create_with_sort(
        &self,
        system_slug: &str,
        model_slug: &str,
        sort: u8,
        data: Value,
    ) -> AppResult<ModelRecordEntity> {
        let model_id = self.resolve_model_id(system_slug, model_slug).await?;
        let new_id = next_id(&self.db, "model_records").await?;
        let now = Utc::now();

        let entity = ModelRecordEntity {
            id: new_id,
            system_id: system_slug.to_string(),
            model_slug: model_slug.to_string(),
            sort: crate::entities::RecordSort(sort),
            data,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        let mut doc = mongodb::bson::to_document(&entity)
            .map_err(|e| AppError::Database(format!("Failed to serialize record: {}", e)))?;
        doc.insert("model_id", model_id);

        let coll = self
            .db
            .collection::<mongodb::bson::Document>("model_records");
        coll.insert_one(doc)
            .await
            .map_err(|e| AppError::Database(format!("Failed to insert record: {}", e)))?;

        Ok(entity)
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
        let mut record = self.get_by_id(system_slug, model_slug, id).await?;
        record.data = data;
        if let Some(s) = sort {
            record.sort = crate::entities::RecordSort(s);
        }
        record.updated_at = Utc::now();

        let bson_data = mongodb::bson::to_bson(&record.data)
            .map_err(|e| AppError::Database(format!("Failed to serialize data payload: {}", e)))?;

        let coll = self
            .db
            .collection::<mongodb::bson::Document>("model_records");
        let filter = doc! {
            "id": id,
            "system_id": system_slug,
            "model_slug": model_slug,
            "deleted_at": null,
        };
        let mut set_fields = doc! {
            "data": bson_data,
            "updated_at": mongodb::bson::to_bson(&record.updated_at).unwrap_or(mongodb::bson::Bson::Null),
        };
        if let Some(s) = sort {
            set_fields.insert("sort", s as i32);
        }
        let update = doc! {
            "$set": set_fields,
        };

        coll.update_one(filter, update)
            .await
            .map_err(|e| AppError::Database(format!("Failed to update record: {}", e)))?;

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
        let coll = self
            .db
            .collection::<mongodb::bson::Document>("model_records");
        let filter = doc! {
            "id": id,
            "system_id": system_slug,
            "model_slug": model_slug,
            "deleted_at": null,
        };
        let now = Utc::now();
        let update = doc! {
            "$set": {
                "deleted_at": mongodb::bson::to_bson(&now).unwrap_or(mongodb::bson::Bson::Null),
            }
        };

        let res = coll
            .update_one(filter, update)
            .await
            .map_err(|e| AppError::Database(format!("Delete record failed: {}", e)))?;

        if res.matched_count == 0 {
            return Err(AppError::NotFound(format!("Record #{} not found", id)));
        }

        Ok(())
    }
}
