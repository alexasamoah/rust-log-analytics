use std::path::PathBuf;

use anyhow::Context;
use clap::{Parser, ValueEnum};
use rust_log_analytics::modules::config::AppConfig;
use rust_log_analytics::modules::output::{render_to_csv, render_to_json, write_output};
use rust_log_analytics::modules::parser::LogFormat;
use rust_log_analytics::run_pipeline;
use tracing::info;

#[derive(Debug, Parser)]
#[command(version, about = "High-performance streaming log analytics engine")]
struct Cli {
    #[arg(long)]
    config: Option<PathBuf>,
    #[arg(long, value_enum)]
    format: Option<FormatArg>,
    #[arg(long)]
    file: Option<PathBuf>,
    #[arg(long, default_value = "")]
    filter: String,
    #[arg(long, default_value = "latency")]
    metric_field: String,
    #[arg(long, default_value = "json")]
    output_format: String,
    #[arg(long)]
    output_file: Option<PathBuf>,
    #[arg(long, value_delimiter = ',')]
    csv_headers: Vec<String>,
}

#[derive(Debug, Clone, ValueEnum)]
enum FormatArg {
    Json,
    Csv,
    Apache,
}

impl From<FormatArg> for LogFormat {
    fn from(value: FormatArg) -> Self {
        match value {
            FormatArg::Json => Self::Json,
            FormatArg::Csv => Self::Csv,
            FormatArg::Apache => Self::Apache,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let cli = Cli::parse();

    let config = if let Some(path) = cli.config {
        AppConfig::from_toml_file(path).context("failed to load config file")?
    } else {
        AppConfig {
            input: rust_log_analytics::modules::config::InputConfig {
                format: cli.format.unwrap_or(FormatArg::Json).into(),
                file: cli.file,
                csv_headers: cli.csv_headers,
            },
            query: rust_log_analytics::modules::config::QueryConfig {
                filter: cli.filter,
                metric_field: cli.metric_field,
            },
            output: rust_log_analytics::modules::config::OutputConfig {
                format: cli.output_format,
                file: cli.output_file,
            },
        }
    };

    let (result, metrics) = run_pipeline(&config).await.context("pipeline failed")?;
    info!(
        ingested = metrics.ingested,
        parsed = metrics.parsed,
        matched = metrics.matched,
        "runtime metrics"
    );

    let rendered = match config.output.format.as_str() {
        "json" => render_to_json(&result)?,
        "csv" => render_to_csv(&result)?,
        other => anyhow::bail!("unsupported output format: {other}"),
    };

    write_output(&rendered, config.output.file.as_deref())?;
    Ok(())
}
