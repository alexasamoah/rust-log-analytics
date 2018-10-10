use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::modules::errors::{LogAnalyticsError, Result};
use crate::modules::parser::LogFormat;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub input: InputConfig,
    pub query: QueryConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    pub format: LogFormat,
    pub file: Option<PathBuf>,
    #[serde(default)]
    pub csv_headers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryConfig {
    #[serde(default)]
    pub filter: String,
    #[serde(default = "default_metric")]
    pub metric_field: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_output_format")]
    pub format: String,
    pub file: Option<PathBuf>,
}

fn default_metric() -> String {
    "latency".to_string()
}

fn default_output_format() -> String {
    "json".to_string()
}

impl AppConfig {
    pub fn from_toml_file(path: impl AsRef<Path>) -> Result<Self> {
        let data = std::fs::read_to_string(path)?;
        let config = toml::from_str(&data)?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        if self.output.format != "json" && self.output.format != "csv" {
            return Err(LogAnalyticsError::Config(
                "output.format must be json or csv".to_string(),
            ));
        }
        Ok(())
    }
}
