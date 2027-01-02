use axum::{extract::{Path, Query, State}, http::HeaderMap, Json};
use serde::Deserialize;

use crate::{
    auth::current_user,
    error::{ApiError, ApiResult},
    handlers::connections::decrypted_dsn,
    inspector::{self, SchemaInfo, TableDetail, TableInfo},
    AppState,
};

#[derive(Deserialize)]
pub struct SchemaQuery { schema: String }

#[derive(Deserialize)]
pub struct TableQuery { schema: String, table: String }

pub async fn list_schemas(
    State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>,
) -> ApiResult<Json<Vec<SchemaInfo>>> {
    current_user(&state.pool, &headers).await?;
    let dsn = decrypted_dsn(&state, id).await?;
    let target = inspector::open_target(&dsn).await?;
    let result = inspector::schemas(&target).await;
    target.close().await;
    result.map(Json)
}

pub async fn list_tables(
    State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>, Query(params): Query<SchemaQuery>,
) -> ApiResult<Json<Vec<TableInfo>>> {
    current_user(&state.pool, &headers).await?;
    if params.schema.is_empty() || params.schema.len() > 200 { return Err(ApiError::BadRequest("Invalid schema name")); }
    let dsn = decrypted_dsn(&state, id).await?;
    let target = inspector::open_target(&dsn).await?;
    let result = inspector::tables(&target, &params.schema).await;
    target.close().await;
    result.map(Json)
}

pub async fn detail(
    State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>, Query(params): Query<TableQuery>,
) -> ApiResult<Json<TableDetail>> {
    current_user(&state.pool, &headers).await?;
    if params.schema.is_empty() || params.table.is_empty() || params.schema.len() > 200 || params.table.len() > 200 {
        return Err(ApiError::BadRequest("Invalid schema or table name"));
    }
    let dsn = decrypted_dsn(&state, id).await?;
    let target = inspector::open_target(&dsn).await?;
    let result = inspector::table_detail(&target, &params.schema, &params.table).await;
    target.close().await;
    result.map(Json)
}
