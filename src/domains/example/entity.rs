use chrono::{DateTime, FixedOffset};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Example {
    pub id: Uuid,
    pub name: String,
    pub status: bool,
    pub created_at: DateTime<FixedOffset>,
    pub created_by: String,
    pub updated_at: DateTime<FixedOffset>,
    pub updated_by: String,
    pub deleted_at: Option<DateTime<FixedOffset>>,
    pub deleted_by: Option<String>,
}
