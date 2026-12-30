use std::time::Duration;

use serde::Serialize;
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};

use crate::error::{ApiError, ApiResult};

pub const TARGET_TIMEOUT: Duration = Duration::from_secs(9);

pub async fn open_target(dsn: &str) -> ApiResult<PgPool> {
    let result = tokio::time::timeout(
        TARGET_TIMEOUT,
        PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(7))
            .idle_timeout(Duration::from_secs(15))
            .connect(dsn),
    ).await;
    match result {
        Ok(Ok(pool)) => Ok(pool),
        _ => Err(ApiError::Unavailable("Could not connect to target. Verify the host, credentials, network and TLS settings.")),
    }
}

pub async fn begin_readonly(pool: &PgPool) -> ApiResult<sqlx::Transaction<'_, sqlx::Postgres>> {
    let mut tx = pool.begin().await.map_err(|_| inspection_error())?;
    sqlx::query("SET TRANSACTION READ ONLY")
        .execute(&mut *tx).await.map_err(|_| inspection_error())?;
    sqlx::query("SET LOCAL statement_timeout = '5000ms'")
        .execute(&mut *tx).await.map_err(|_| inspection_error())?;
    Ok(tx)
}

pub fn inspection_error() -> ApiError {
    ApiError::Unavailable("Could not inspect schema. Check catalog permissions and target availability.")
}

#[derive(Serialize, FromRow)]
pub struct SchemaInfo {
    pub name: String,
    pub tables: i64,
}

#[derive(Serialize, FromRow)]
pub struct TableInfo {
    pub name: String,
    pub kind: String,
    pub estimated_rows: i64,
    pub total_bytes: i64,
    pub description: Option<String>,
}

#[derive(Serialize, FromRow)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub default_expr: Option<String>,
    pub is_primary: bool,
}

#[derive(Serialize, FromRow)]
pub struct IndexInfo {
    pub name: String,
    pub is_unique: bool,
    pub is_primary: bool,
    pub definition: String,
}

#[derive(Serialize, FromRow)]
pub struct ForeignKeyInfo {
    pub name: String,
    pub referenced_schema: String,
    pub referenced_table: String,
    pub definition: String,
}

#[derive(Serialize)]
pub struct TableDetail {
    pub schema: String,
    pub table: String,
    pub columns: Vec<ColumnInfo>,
    pub indexes: Vec<IndexInfo>,
    pub foreign_keys: Vec<ForeignKeyInfo>,
}

pub async fn schemas(pool: &PgPool) -> ApiResult<Vec<SchemaInfo>> {
    let mut tx = begin_readonly(pool).await?;
    let result = sqlx::query_as::<_, SchemaInfo>(
        "SELECT n.nspname AS name, \
                COUNT(c.oid) FILTER (WHERE c.relkind IN ('r','p','v','m','f'))::bigint AS tables \
         FROM pg_catalog.pg_namespace n \
         LEFT JOIN pg_catalog.pg_class c ON c.relnamespace = n.oid \
         WHERE n.nspname <> 'information_schema' AND n.nspname <> 'pg_catalog' \
           AND n.nspname NOT LIKE 'pg_toast%' AND n.nspname NOT LIKE 'pg_temp_%' \
         GROUP BY n.nspname ORDER BY n.nspname LIMIT 100"
    ).fetch_all(&mut *tx).await.map_err(|_| inspection_error())?;
    Ok(result)
}

pub async fn tables(pool: &PgPool, schema: &str) -> ApiResult<Vec<TableInfo>> {
    let mut tx = begin_readonly(pool).await?;
    let result = sqlx::query_as::<_, TableInfo>(
        "SELECT c.relname AS name, \
         CASE c.relkind WHEN 'r' THEN 'table' WHEN 'p' THEN 'partitioned' \
         WHEN 'v' THEN 'view' WHEN 'm' THEN 'materialized' ELSE 'foreign' END AS kind, \
         GREATEST(c.reltuples, 0)::bigint AS estimated_rows, \
         pg_catalog.pg_total_relation_size(c.oid)::bigint AS total_bytes, \
         pg_catalog.obj_description(c.oid, 'pg_class') AS description \
         FROM pg_catalog.pg_class c \
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = $1 AND c.relkind IN ('r','p','v','m','f') \
         ORDER BY c.relname LIMIT 500"
    ).bind(schema).fetch_all(&mut *tx).await.map_err(|_| inspection_error())?;
    Ok(result)
}

pub async fn table_detail(pool: &PgPool, schema: &str, table: &str) -> ApiResult<TableDetail> {
    let mut tx = begin_readonly(pool).await?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM pg_catalog.pg_class c \
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = $1 AND c.relname = $2 AND c.relkind IN ('r','p','v','m','f'))"
    ).bind(schema).bind(table).fetch_one(&mut *tx).await.map_err(|_| inspection_error())?;
    if !exists { return Err(ApiError::NotFound); }

    let columns = sqlx::query_as::<_, ColumnInfo>(
        "SELECT a.attname AS name, \
         pg_catalog.format_type(a.atttypid, a.atttypmod) AS data_type, \
         NOT a.attnotnull AS nullable, \
         pg_catalog.pg_get_expr(d.adbin, d.adrelid) AS default_expr, \
         EXISTS(SELECT 1 FROM pg_catalog.pg_constraint con \
                WHERE con.conrelid = c.oid AND con.contype = 'p' AND a.attnum = ANY(con.conkey)) AS is_primary \
         FROM pg_catalog.pg_attribute a \
         JOIN pg_catalog.pg_class c ON c.oid = a.attrelid \
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
         LEFT JOIN pg_catalog.pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum \
         WHERE n.nspname = $1 AND c.relname = $2 AND a.attnum > 0 AND NOT a.attisdropped \
         ORDER BY a.attnum LIMIT 500"
    ).bind(schema).bind(table).fetch_all(&mut *tx).await.map_err(|_| inspection_error())?;

    let indexes = sqlx::query_as::<_, IndexInfo>(
        "SELECT i.relname AS name, x.indisunique AS is_unique, x.indisprimary AS is_primary, \
                pg_catalog.pg_get_indexdef(x.indexrelid) AS definition \
         FROM pg_catalog.pg_index x \
         JOIN pg_catalog.pg_class c ON c.oid = x.indrelid \
         JOIN pg_catalog.pg_class i ON i.oid = x.indexrelid \
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = $1 AND c.relname = $2 ORDER BY i.relname LIMIT 200"
    ).bind(schema).bind(table).fetch_all(&mut *tx).await.map_err(|_| inspection_error())?;

    let foreign_keys = sqlx::query_as::<_, ForeignKeyInfo>(
        "SELECT con.conname AS name, rn.nspname AS referenced_schema, \
                rt.relname AS referenced_table, \
                pg_catalog.pg_get_constraintdef(con.oid) AS definition \
         FROM pg_catalog.pg_constraint con \
         JOIN pg_catalog.pg_class t ON t.oid = con.conrelid \
         JOIN pg_catalog.pg_namespace n ON n.oid = t.relnamespace \
         JOIN pg_catalog.pg_class rt ON rt.oid = con.confrelid \
         JOIN pg_catalog.pg_namespace rn ON rn.oid = rt.relnamespace \
         WHERE n.nspname = $1 AND t.relname = $2 AND con.contype = 'f' \
         ORDER BY con.conname LIMIT 200"
    ).bind(schema).bind(table).fetch_all(&mut *tx).await.map_err(|_| inspection_error())?;
    Ok(TableDetail { schema: schema.to_owned(), table: table.to_owned(), columns, indexes, foreign_keys })
}
