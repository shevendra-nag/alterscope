mod auth;
mod config;
mod crypto;
mod error;
mod handlers;
mod inspector;
mod models;
mod security;

use std::time::Duration;

use anyhow::{Context, Result};
use axum::{extract::DefaultBodyLimit, http::StatusCode, middleware, routing::{delete, get, post}, Router};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tracing_subscriber::EnvFilter;

use config::Config;
use crypto::Crypto;

#[derive(Clone)]
pub struct AppState {
    pool: PgPool,
    crypto: Crypto,
    bootstrap_token: String,
    app_origin: String,
    cookie_secure: bool,
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/auth/setup-status", get(handlers::auth::setup_status))
        .route("/auth/setup", post(handlers::auth::setup))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/logout", post(handlers::auth::logout))
        .route("/auth/me", get(handlers::auth::me))
        .route("/dashboard", get(handlers::dashboard::summary))
        .route("/connections", get(handlers::connections::list).post(handlers::connections::create))
        .route("/connections/{id}", delete(handlers::connections::delete))
        .route("/connections/{id}/check", post(handlers::connections::check))
        .route("/connections/{id}/schemas", get(handlers::explorer::list_schemas))
        .route("/connections/{id}/tables", get(handlers::explorer::list_tables))
        .route("/connections/{id}/table", get(handlers::explorer::detail))
        .route("/activity", get(handlers::activity::list))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(middleware::from_fn_with_state(state.clone(), security::browser_guard));

    Router::new()
        .route("/healthz", get(|| async { StatusCode::NO_CONTENT }))
        .route("/readyz", get(ready))
        .nest("/api/v1", api)
        .layer(middleware::from_fn(security::response_headers))
        .with_state(state)
}

async fn ready(axum::extract::State(state): axum::extract::State<AppState>) -> StatusCode {
    match sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.pool).await {
        Ok(1) => StatusCode::NO_CONTENT,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let config = Config::from_env()?;
    let crypto = Crypto::new(&config.encryption_key)?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&config.database_url)
        .await
        .context("failed to connect to application PostgreSQL database")?;
    sqlx::migrate!("./migrations").run(&pool).await.context("database migration failed")?;
    let maintenance_pool = pool.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60 * 60));
        loop {
            interval.tick().await;
            if let Err(error) = sqlx::query("DELETE FROM sessions WHERE expires_at < now()")
                .execute(&maintenance_pool).await {
                tracing::warn!(error = %error, "expired session cleanup failed");
            }
            if let Err(error) = sqlx::query("DELETE FROM login_failures WHERE created_at < now() - interval '1 day'")
                .execute(&maintenance_pool).await {
                tracing::warn!(error = %error, "login failure cleanup failed");
            }
        }
    });
    let state = AppState {
        pool,
        crypto,
        bootstrap_token: config.bootstrap_token,
        app_origin: config.app_origin,
        cookie_secure: config.cookie_secure,
    };
    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    tracing::info!(address = %config.bind_addr, "AlterScope API listening");
    axum::serve(listener, router(state)).await?;
    Ok(())
}
