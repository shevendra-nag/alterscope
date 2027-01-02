use axum::{extract::State, http::HeaderMap, Json};
use serde::Serialize;

use crate::{auth::current_user, error::ApiResult, models::{AuditEvent, ConnectionView}, AppState};

#[derive(Serialize)]
pub struct DashboardSummary {
    connections: i64,
    healthy: i64,
    attention: i64,
    unchecked: i64,
    recent_connections: Vec<ConnectionView>,
    recent_activity: Vec<AuditEvent>,
}

pub async fn summary(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<DashboardSummary>> {
    current_user(&state.pool, &headers).await?;
    let (connections, healthy, attention, unchecked): (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*)::bigint, \
         COUNT(*) FILTER (WHERE status='healthy')::bigint, \
         COUNT(*) FILTER (WHERE status='error')::bigint, \
         COUNT(*) FILTER (WHERE status='unchecked')::bigint \
         FROM connections"
    ).fetch_one(&state.pool).await?;
    let recent_connections = sqlx::query_as::<_, ConnectionView>(
        "SELECT id, name, host, database_name, ssl_mode, status, checked_at, created_at, updated_at \
         FROM connections ORDER BY created_at DESC LIMIT 5"
    ).fetch_all(&state.pool).await?;
    let recent_activity = crate::handlers::activity::fetch_events(&state.pool, 6).await?;
    Ok(Json(DashboardSummary { connections, healthy, attention, unchecked, recent_connections, recent_activity }))
}
