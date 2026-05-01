use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::{errors::app_error::AppError, utils::extract_env};

pub struct AppDatabase {
    pub db_conn: DatabaseConnection,
}

impl AppDatabase {
    pub async fn new() -> Result<Self, AppError> {
        let db_url = extract_env::<String>("DATABASE_URL")?;

        let server_env = extract_env::<String>("ENVIRONMENT")?;

        let show_logging = server_env != "production".to_string();

        let mut opt = ConnectOptions::new(&db_url);
        opt.max_connections(100)
            .min_connections(5)
            .connect_timeout(Duration::from_secs(8))
            .acquire_timeout(Duration::from_secs(8))
            .idle_timeout(Duration::from_secs(8))
            .max_lifetime(Duration::from_secs(8))
            .sqlx_logging(show_logging)
            .sqlx_logging_level(log::LevelFilter::Info);

        let db_conn = Database::connect(opt).await.map_err(|e| {
            AppError::EnvReadError(format!("Failed to connect to the database: {}", e))
        })?;

        Ok(AppDatabase { db_conn })
    }

    pub fn connection(&self) -> &DatabaseConnection {
        &self.db_conn
    }
}
