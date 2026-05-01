use crate::errors::app_error::AppError;

pub fn extract_env<T>(key: &str) -> Result<T, AppError>
where
    T: std::str::FromStr,
{
    std::env::var(key)
        .map_err(|_| AppError::EnvReadError(key.to_string()))?
        .parse::<T>()
        .map_err(|_| {
            AppError::EnvReadError(format!("Failed to parse environment variable: {}", key))
        })
}
