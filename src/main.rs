use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use dotenv::dotenv;
use pie_lib::{
    config::database::AppDatabase, errors::app_error::AppError, router::load_routes,
    utils::extract_env,
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let database = AppDatabase::new().await?;

    let app = load_routes(&database);

    let port = extract_env::<u16>("PORT")?;
    let ip_address = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port));

    log::info!("Cooking pie on http://{}", ip_address);

    let listener = tokio::net::TcpListener::bind(ip_address)
        .await
        .map_err(|e| AppError::EnvReadError(format!("Failed to bind to port: {}", e)))?;

    axum::serve(listener, app)
        .await
        .map_err(|err| AppError::StartupError(err.to_string()))?;

    Ok(())
}
