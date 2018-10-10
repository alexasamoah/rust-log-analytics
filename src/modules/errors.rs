use thiserror::Error;

pub type Result<T> = std::result::Result<T, LogAnalyticsError>;

#[derive(Debug, Error)]
pub enum LogAnalyticsError {
    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("toml de error: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("toml ser error: {0}")]
    TomlSer(#[from] toml::ser::Error),
    #[error("polars error: {0}")]
    Polars(#[from] polars::error::PolarsError),
    #[error("config error: {0}")]
    Config(String),
}
