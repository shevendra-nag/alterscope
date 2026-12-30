use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, Request},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};

use crate::{error::ApiError, AppState};

pub const COOKIE_NAME: &str = "as_session";
pub const SESSION_SECONDS: i64 = 60 * 60 * 24 * 7;

pub fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

pub fn cookie(token: &str, secure: bool) -> String {
    format!(
        "{COOKIE_NAME}={token}; Path=/api/v1; HttpOnly; SameSite=Strict; Max-Age={SESSION_SECONDS}{}",
        if secure { "; Secure" } else { "" }
    )
}

pub fn expire_cookie(secure: bool) -> String {
    format!(
        "{COOKIE_NAME}=; Path=/api/v1; HttpOnly; SameSite=Strict; Max-Age=0{}",
        if secure { "; Secure" } else { "" }
    )
}

pub fn session_from(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::COOKIE)?.to_str().ok()?.split(';').find_map(|entry| {
        let (key, value) = entry.trim().split_once('=')?;
        (key == COOKIE_NAME).then_some(value)
    })
}

pub async fn browser_guard(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    if !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS") {
        if let Some(origin) = request.headers().get(header::ORIGIN) {
            if origin.as_bytes() != state.app_origin.as_bytes() {
                return ApiError::Forbidden.into_response();
            }
        }
        if request.headers().get("sec-fetch-site")
            .and_then(|value| value.to_str().ok()) == Some("cross-site")
        {
            return ApiError::Forbidden.into_response();
        }
    }
    next.run(request).await
}

pub async fn response_headers(request: Request<axum::body::Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert("content-security-policy", HeaderValue::from_static("frame-ancestors 'none'"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cookies_are_strict_and_httponly() {
        let value = cookie("token123", true);
        assert!(value.contains("HttpOnly"));
        assert!(value.contains("SameSite=Strict"));
        assert!(value.contains("; Secure"));
    }
    #[test]
    fn token_hash_is_repeatable() {
        assert_eq!(token_hash("abc"), token_hash("abc"));
        assert_ne!(token_hash("abc"), token_hash("def"));
    }
}
