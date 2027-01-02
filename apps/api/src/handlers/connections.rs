use axum::{extract::{Path, State}, http::HeaderMap, Json};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use url::Url;

use crate::{
    auth::{audit, current_user},
    error::{ApiError, ApiResult},
    inspector::open_target,
    models::ConnectionView,
    AppState,
};

#[derive(Deserialize)]
pub struct CreateConnection {
    name: String,
    dsn: String,
}

#[derive(Debug)]
pub struct TargetAddress {
    pub host: String,
    pub database_name: String,
    pub ssl_mode: String,
}

pub fn parse_target(dsn: &str) -> ApiResult<TargetAddress> {
    if dsn.len() > 2048 { return Err(ApiError::BadRequest("Connection URL is too long")); }
    let url = Url::parse(dsn).map_err(|_| ApiError::BadRequest("Enter a valid PostgreSQL connection URL"))?;
    if !matches!(url.scheme(), "postgres" | "postgresql") || url.fragment().is_some() {
        return Err(ApiError::BadRequest("Only PostgreSQL connection URLs are supported"));
    }
    let host = url.host_str().ok_or(ApiError::BadRequest("Connection URL must include a host"))?.to_owned();
    let database_name = url.path().trim_start_matches('/').to_owned();
    if host.is_empty() || database_name.is_empty() || database_name.len() > 255 {
        return Err(ApiError::BadRequest("Connection URL needs a hostname and database name"));
    }
    let ssl_mode = url.query_pairs().find(|(key, _)| key == "sslmode")
        .map(|(_, value)| value.into_owned()).unwrap_or_else(|| "prefer".into());
    if !matches!(ssl_mode.as_str(), "disable" | "allow" | "prefer" | "require" | "verify-ca" | "verify-full") {
        return Err(ApiError::BadRequest("Invalid PostgreSQL sslmode"));
    }
    Ok(TargetAddress { host, database_name, ssl_mode })
}

pub async fn list(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Vec<ConnectionView>>> {
    current_user(&state.pool, &headers).await?;
    let items = sqlx::query_as::<_, ConnectionView>(
        "SELECT id, name, host, database_name, ssl_mode, status, checked_at, created_at, updated_at \
         FROM connections ORDER BY created_at DESC LIMIT 200"
    ).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn create(
    State(state): State<AppState>, headers: HeaderMap, Json(input): Json<CreateConnection>,
) -> ApiResult<Json<ConnectionView>> {
    let user = current_user(&state.pool, &headers).await?;
    let name = input.name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(ApiError::BadRequest("Connection name must be between 1 and 100 characters"));
    }
    let address = parse_target(&input.dsn)?;
    let ciphertext = state.crypto.encrypt(&input.dsn).map_err(|_| ApiError::Internal)?;
    let record = sqlx::query_as::<_, ConnectionView>(
        "INSERT INTO connections(name, encrypted_dsn, host, database_name, ssl_mode, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, name, host, database_name, ssl_mode, status, checked_at, created_at, updated_at"
    )
    .bind(name).bind(ciphertext).bind(address.host).bind(address.database_name)
    .bind(address.ssl_mode).bind(user.id).fetch_one(&state.pool).await?;
    audit(&state.pool, user.id, "connection.created", Some(record.id), name).await?;
    Ok(Json(record))
}

pub async fn delete(
    State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>,
) -> ApiResult<axum::http::StatusCode> {
    let user = current_user(&state.pool, &headers).await?;
    let result = sqlx::query("DELETE FROM connections WHERE id = $1")
        .bind(id).execute(&state.pool).await?;
    if result.rows_affected() == 0 { return Err(ApiError::NotFound); }
    audit(&state.pool, user.id, "connection.deleted", None, "Connection removed").await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct CheckResult { status: &'static str, checked_at: DateTime<Utc> }

pub async fn check(
    State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>,
) -> ApiResult<Json<CheckResult>> {
    let user = current_user(&state.pool, &headers).await?;
    let dsn = decrypted_dsn(&state, id).await?;
    let result = open_target(&dsn).await;
    let (status, error) = match result {
        Ok(pool) => {
            let ok = sqlx::query_scalar::<_, i32>("SELECT 1")
                .fetch_one(&pool).await.is_ok();
            pool.close().await;
            if ok { ("healthy", None) } else { ("error", Some(ApiError::Unavailable("Target database did not respond to a health query"))) }
        }
        Err(err) => ("error", Some(err)),
    };
    let checked_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE connections SET status = $1, checked_at = now(), updated_at = now() \
         WHERE id = $2 RETURNING checked_at"
    ).bind(status).bind(id).fetch_one(&state.pool).await?;
    audit(&state.pool, user.id, "connection.checked", Some(id), status).await?;
    if let Some(error) = error { return Err(error); }
    Ok(Json(CheckResult { status, checked_at }))
}

#[derive(FromRow)]
struct StoredConnection { encrypted_dsn: String }

pub async fn decrypted_dsn(state: &AppState, id: i64) -> ApiResult<String> {
    let row = sqlx::query_as::<_, StoredConnection>(
        "SELECT encrypted_dsn FROM connections WHERE id = $1"
    ).bind(id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    state.crypto.decrypt(&row.encrypted_dsn).map_err(|_| ApiError::Internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_target_without_exposing_password() {
        let target = parse_target("postgresql://reader:topsecret@db.local:5432/sales?sslmode=require").unwrap();
        assert_eq!(target.host, "db.local");
        assert_eq!(target.database_name, "sales");
        assert_eq!(target.ssl_mode, "require");
    }
    #[test]
    fn rejects_non_postgres_urls_and_missing_database() {
        assert!(parse_target("http://localhost:5432/example").is_err());
        assert!(parse_target("postgresql://localhost").is_err());
    }
}
