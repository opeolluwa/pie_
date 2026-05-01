use axum::{Router, routing::get};
use pie_lib::errors::app_error::AppError;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let app = Router::<()>::new().route("/", get(|| async { "Hello, World!" }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:6000")
        .await
        .map_err(|e| AppError::EnvReadError(format!("Failed to bind to port: {}", e)))?;

    Ok(())
}
