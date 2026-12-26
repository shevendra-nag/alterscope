use axum::http::HeaderMap;
use sqlx::PgPool;

use crate::{error::{ApiError, ApiResult}, models::UserView, security};

pub async fn current_user(pool: &PgPool, headers: &HeaderMap) -> ApiResult<UserView> {
    let token = security::session_from(headers).ok_or(ApiError::Unauthorized)?;
    if token.len() > 150 { return Err(ApiError::Unauthorized); }
    let hash = security::token_hash(token);
    let user = sqlx::query_as::<_, UserView>(
        "SELECT u.id, u.display_name, u.email, u.created_at \
         FROM sessions s JOIN users u ON u.id = s.user_id \
         WHERE s.token_hash = $1 AND s.expires_at > now()"
    )
    .bind(hash)
    .fetch_optional(pool)
    .await?;
    user.ok_or(ApiError::Unauthorized)
}

pub async fn audit(pool: &PgPool, actor_id: i64, action: &str, connection_id: Option<i64>, detail: &str) -> ApiResult<()> {
    sqlx::query("INSERT INTO audit_events (actor_id, action, connection_id, detail) VALUES ($1, $2, $3, $4)")
        .bind(actor_id).bind(action).bind(connection_id).bind(detail)
        .execute(pool).await?;
    Ok(())
}

pub fn clean_email(email: &str) -> ApiResult<String> {
    let email = email.trim().to_lowercase();
    let (user, domain) = email.split_once('@').ok_or(ApiError::BadRequest("Enter a valid email address"))?;
    if email.len() > 254 || user.is_empty() || domain.is_empty() || !domain.contains('.') || email.chars().any(char::is_whitespace) {
        return Err(ApiError::BadRequest("Enter a valid email address"));
    }
    Ok(email)
}

pub fn valid_password(value: &str) -> ApiResult<()> {
    if !(12..=256).contains(&value.len()) {
        return Err(ApiError::BadRequest("Password must be between 12 and 256 bytes"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_email() {
        assert_eq!(clean_email("  Admin@Example.Com ").unwrap(), "admin@example.com");
        assert!(clean_email("admin").is_err());
        assert!(clean_email("a@b").is_err());
    }
    #[test]
    fn requires_long_passwords() {
        assert!(valid_password("short").is_err());
        assert!(valid_password("a reasonably long password").is_ok());
    }
}
