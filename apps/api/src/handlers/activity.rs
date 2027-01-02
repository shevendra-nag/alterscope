use axum::{extract::State, http::HeaderMap, Json};
use sqlx::PgPool;

use crate::{auth::current_user, error::ApiResult, models::AuditEvent, AppState};

pub async fn fetch_events(pool: &PgPool, limit: i64) -> ApiResult<Vec<AuditEvent>> {
    Ok(sqlx::query_as::<_, AuditEvent>(
        "SELECT e.id, e.action, u.display_name AS actor, e.detail, e.connection_id, e.created_at \
         FROM audit_events e LEFT JOIN users u ON u.id = e.actor_id \
         ORDER BY e.created_at DESC, e.id DESC LIMIT $1"
    ).bind(limit).fetch_all(pool).await?)
}

pub async fn list(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Vec<AuditEvent>>> {
    current_user(&state.pool, &headers).await?;
    Ok(Json(fetch_events(&state.pool, 100).await?))
}
