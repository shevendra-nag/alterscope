use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

#[derive(Debug)]
pub enum ApiError {
    BadRequest(&'static str),
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict(&'static str),
    RateLimited,
    Unavailable(&'static str),
    Internal,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "Invalid credentials or session"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "This action is not permitted"),
            Self::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            Self::Conflict(message) => (StatusCode::CONFLICT, message),
            Self::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "Too many attempts; try again later"),
            Self::Unavailable(message) => (StatusCode::BAD_GATEWAY, message),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "An internal error occurred"),
        };
        (status, Json(json!({"error": message}))).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(error = %error, "database operation failed");
        Self::Internal
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
