use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct UserView {
    pub id: i64,
    pub display_name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ConnectionView {
    pub id: i64,
    pub name: String,
    pub host: String,
    pub database_name: String,
    pub ssl_mode: String,
    pub status: String,
    pub checked_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AuditEvent {
    pub id: i64,
    pub action: String,
    pub actor: Option<String>,
    pub detail: String,
    pub connection_id: Option<i64>,
    pub created_at: DateTime<Utc>,
}
