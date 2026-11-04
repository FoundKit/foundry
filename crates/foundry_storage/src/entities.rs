use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SystemEntity {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub status: i16,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Subsystem entity enriched with live statistics (model, config, record counts)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SystemItem {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub status: i16,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(default)]
    pub models_count: i64,
    #[sqlx(default)]
    pub configs_count: i64,
    #[sqlx(default)]
    pub records_count: i64,
}

/// Detailed subsystem statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub status: i16,
    pub created_at: DateTime<Utc>,
    pub models_count: u64,
    pub configs_count: u64,
    pub records_count: u64,
    pub audit_logs_count: u64,
}

/// Platform-wide statistical summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformSummary {
    pub total_systems: u64,
    pub active_systems: u64,
    pub total_models: u64,
    pub total_records: u64,
    pub total_admins: u64,
    pub total_audit_logs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SystemConfigEntity {
    pub id: i64,
    pub system_id: String,
    pub key: String,
    pub label: String,
    pub value_type: String,
    pub value: Option<serde_json::Value>,
    pub options: serde_json::Value,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ModelEntity {
    pub id: i64,
    pub system_id: String,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub status: i16,
    pub permissions: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ModelFieldEntity {
    pub id: i64,
    pub model_id: i64,
    pub name: String,
    pub label: String,
    pub field_type: String,
    pub is_required: bool,
    pub default_value: Option<serde_json::Value>,
    pub options: serde_json::Value,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Information about an active relation field in another model referencing this model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ReferencingFieldInfo {
    pub system_slug: String,
    pub model_name: String,
    pub model_slug: String,
    pub field_label: String,
    pub field_name: String,
}

/// Dynamic model export representation, containing model metadata and its field definitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelExportItem {
    pub id: i64,
    pub system_id: String,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub status: i16,
    pub permissions: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub fields: Vec<ModelFieldEntity>,
}

impl ModelExportItem {
    pub fn from_entity(model: ModelEntity, fields: Vec<ModelFieldEntity>) -> Self {
        Self {
            id: model.id,
            system_id: model.system_id,
            slug: model.slug,
            name: model.name,
            description: model.description,
            is_system: model.is_system,
            status: model.status,
            permissions: model.permissions,
            created_at: model.created_at,
            updated_at: model.updated_at,
            deleted_at: model.deleted_at,
            fields,
        }
    }
}

/// Single-byte unsigned integer wrapper for dynamic record display/query ordering (0-255, default 255)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RecordSort(pub u8);

impl Default for RecordSort {
    fn default() -> Self {
        Self(255)
    }
}

impl RecordSort {
    pub const DEFAULT: Self = Self(255);

    pub fn new(val: u8) -> Self {
        Self(val)
    }

    pub fn value(&self) -> u8 {
        self.0
    }
}

impl std::ops::Deref for RecordSort {
    type Target = u8;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for RecordSort {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<u8> for RecordSort {
    fn from(v: u8) -> Self {
        Self(v)
    }
}

impl From<RecordSort> for u8 {
    fn from(v: RecordSort) -> Self {
        v.0
    }
}

impl std::fmt::Display for RecordSort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(any(feature = "mysql", feature = "mariadb"))]
impl sqlx::Type<sqlx::MySql> for RecordSort {
    fn type_info() -> sqlx::mysql::MySqlTypeInfo {
        <u8 as sqlx::Type<sqlx::MySql>>::type_info()
    }
    fn compatible(ty: &sqlx::mysql::MySqlTypeInfo) -> bool {
        <u8 as sqlx::Type<sqlx::MySql>>::compatible(ty)
    }
}

#[cfg(any(feature = "mysql", feature = "mariadb"))]
impl<'r> sqlx::Decode<'r, sqlx::MySql> for RecordSort {
    fn decode(value: sqlx::mysql::MySqlValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let v = <u8 as sqlx::Decode<sqlx::MySql>>::decode(value)?;
        Ok(Self(v))
    }
}

#[cfg(any(feature = "mysql", feature = "mariadb"))]
impl<'q> sqlx::Encode<'q, sqlx::MySql> for RecordSort {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<u8>,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        <u8 as sqlx::Encode<sqlx::MySql>>::encode_by_ref(&self.0, buf)
    }
}

#[cfg(feature = "postgres")]
impl sqlx::Type<sqlx::Postgres> for RecordSort {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <i16 as sqlx::Type<sqlx::Postgres>>::type_info()
    }
    fn compatible(ty: &sqlx::postgres::PgTypeInfo) -> bool {
        <i16 as sqlx::Type<sqlx::Postgres>>::compatible(ty)
    }
}

#[cfg(feature = "postgres")]
impl<'r> sqlx::Decode<'r, sqlx::Postgres> for RecordSort {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let v = <i16 as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        Ok(Self(v.clamp(0, 255) as u8))
    }
}

#[cfg(feature = "postgres")]
impl<'q> sqlx::Encode<'q, sqlx::Postgres> for RecordSort {
    fn encode_by_ref(
        &self,
        buf: &mut sqlx::postgres::PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        let v = self.0 as i16;
        <i16 as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&v, buf)
    }
}

fn default_record_sort() -> RecordSort {
    RecordSort::DEFAULT
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ModelRecordEntity {
    pub id: i64,
    pub system_id: String,
    pub model_slug: String,
    #[sqlx(default)]
    #[serde(default = "default_record_sort")]
    pub sort: RecordSort,
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AdminEntity {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub password_hash: String,
    pub role: String,
    pub allowed_systems: serde_json::Value,
    pub status: i16,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLogEntity {
    pub id: i64,
    pub admin_id: Option<Uuid>,
    pub admin_username: Option<String>,
    pub system_slug: Option<String>,
    pub method: String,
    pub path: String,
    pub action_name: Option<String>,
    pub headers: serde_json::Value,
    pub query_params: Option<String>,
    pub body_params: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub status_code: Option<i16>,
    pub duration_ms: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ApplicationEntity {
    pub id: Uuid,
    pub system_id: String,
    pub name: String,
    pub token: String,
    pub description: Option<String>,
    pub status: i16,
    pub permissions: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    pub deleted_at: Option<DateTime<Utc>>,
}
