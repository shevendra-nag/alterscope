use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue},
    Json,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::{
    auth::{clean_email, current_user, valid_password},
    error::{ApiError, ApiResult},
    models::UserView,
    security::{self, SESSION_SECONDS},
    AppState,
};

#[derive(Serialize)]
pub struct SetupStatus { pub needs_setup: bool }

pub async fn setup_status(State(state): State<AppState>) -> ApiResult<Json<SetupStatus>> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&state.pool).await?;
    Ok(Json(SetupStatus { needs_setup: count == 0 }))
}

#[derive(Deserialize)]
pub struct SetupInput {
    setup_token: String,
    display_name: String,
    email: String,
    password: String,
}

pub async fn setup(
    State(state): State<AppState>, Json(input): Json<SetupInput>,
) -> ApiResult<(HeaderMap, Json<UserView>)> {
    if input.setup_token.len() != state.bootstrap_token.len()
        || !bool::from(input.setup_token.as_bytes().ct_eq(state.bootstrap_token.as_bytes()))
    {
        return Err(ApiError::Unauthorized);
    }
    let name = input.display_name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(ApiError::BadRequest("Display name must be between 1 and 100 characters"));
    }
    let email = clean_email(&input.email)?;
    valid_password(&input.password)?;
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(input.password.as_bytes(), &salt)
        .map_err(|_| ApiError::Internal)?.to_string();

    let mut tx = state.pool.begin().await?;
    // Serialize concurrent setup attempts; only the first administrator may be created.
    sqlx::query("SELECT pg_advisory_xact_lock(12836001)")
        .execute(&mut *tx).await?;
    let existing: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&mut *tx).await?;
    if existing != 0 { return Err(ApiError::Conflict("Administrator is already configured")); }
    let user = sqlx::query_as::<_, UserView>(
        "INSERT INTO users(display_name, email, password_hash) VALUES ($1, $2, $3) \
         RETURNING id, display_name, email, created_at"
    ).bind(name).bind(email).bind(password_hash).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    let headers = issue_session(&state, user.id).await?;
    Ok((headers, Json(user)))
}

#[derive(Deserialize)]
pub struct LoginInput { email: String, password: String }

pub async fn login(
    State(state): State<AppState>, Json(input): Json<LoginInput>,
) -> ApiResult<(HeaderMap, Json<UserView>)> {
    if input.email.len() > 254 || input.password.len() > 256 {
        return Err(ApiError::Unauthorized);
    }
    let email = clean_email(&input.email).map_err(|_| ApiError::Unauthorized)?;
    let failures: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM login_failures WHERE email = $1 AND created_at > now() - interval '15 minutes'"
    ).bind(&email).fetch_one(&state.pool).await?;
    if failures >= 8 { return Err(ApiError::RateLimited); }
    let record: Option<(i64, String)> = sqlx::query_as(
        "SELECT id, password_hash FROM users WHERE email = $1"
    ).bind(&email).fetch_optional(&state.pool).await?;
    let valid = record.as_ref().map(|(_, hashed)| {
        PasswordHash::new(hashed)
            .ok()
            .map(|hash| Argon2::default().verify_password(input.password.as_bytes(), &hash).is_ok())
            .unwrap_or(false)
    }).unwrap_or(false);
    if !valid {
        sqlx::query("INSERT INTO login_failures(email) VALUES ($1)")
            .bind(&email).execute(&state.pool).await?;
        return Err(ApiError::Unauthorized);
    }
    sqlx::query("DELETE FROM login_failures WHERE email = $1")
        .bind(&email).execute(&state.pool).await?;
    let user = sqlx::query_as::<_, UserView>(
        "SELECT id, display_name, email, created_at FROM users WHERE id = $1"
    ).bind(record.expect("valid password implies user").0).fetch_one(&state.pool).await?;
    let headers = issue_session(&state, user.id).await?;
    Ok((headers, Json(user)))
}

async fn issue_session(state: &AppState, user_id: i64) -> ApiResult<HeaderMap> {
    let mut random = [0_u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut random);
    let token = URL_SAFE_NO_PAD.encode(random);
    sqlx::query(
        "INSERT INTO sessions(token_hash, user_id, expires_at) \
         VALUES ($1, $2, now() + ($3::bigint * interval '1 second'))"
    ).bind(security::token_hash(&token)).bind(user_id).bind(SESSION_SECONDS)
        .execute(&state.pool).await?;
    let mut headers = HeaderMap::new();
    headers.insert(header::SET_COOKIE,
        HeaderValue::from_str(&security::cookie(&token, state.cookie_secure)).map_err(|_| ApiError::Internal)?);
    Ok(headers)
}

pub async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<UserView>> {
    Ok(Json(current_user(&state.pool, &headers).await?))
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<HeaderMap> {
    if let Some(token) = security::session_from(&headers) {
        if token.len() < 150 {
            sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
                .bind(security::token_hash(token)).execute(&state.pool).await?;
        }
    }
    let mut result = HeaderMap::new();
    result.insert(header::SET_COOKIE,
        HeaderValue::from_str(&security::expire_cookie(state.cookie_secure)).map_err(|_| ApiError::Internal)?);
    Ok(result)
}
