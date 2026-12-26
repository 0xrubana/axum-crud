use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub enum AppError {
    NotFound,
    Validation(&'static str),
    Database(sqlx::Error),
}

// Memungkinkan operator `?` dipakai langsung pada query sqlx.
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "todo tidak ditemukan"),
            AppError::Validation(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            AppError::Database(err) => {
                // Detail error hanya dicatat di server, tidak dikirim ke client.
                eprintln!("database error: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "terjadi kesalahan pada server",
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
