use std::io::Write;

use rust_log_analytics::modules::config::{AppConfig, InputConfig, OutputConfig, QueryConfig};
use rust_log_analytics::modules::parser::LogFormat;

#[tokio::test]
async fn pipeline_filters_and_aggregates_json_logs() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "{{\"latency\": 10, \"service\": \"api\"}}").unwrap();
    writeln!(file, "{{\"latency\": 20, \"service\": \"api\"}}").unwrap();
    writeln!(file, "{{\"latency\": 30, \"service\": \"worker\"}}").unwrap();

    let config = AppConfig {
        input: InputConfig {
            format: LogFormat::Json,
            file: Some(file.path().to_path_buf()),
            csv_headers: vec![],
        },
        query: QueryConfig {
            filter: "service=api".to_string(),
            metric_field: "latency".to_string(),
        },
        output: OutputConfig {
            format: "json".to_string(),
            file: None,
        },
    };

    let (result, metrics) = rust_log_analytics::run_pipeline(&config).await.unwrap();

    assert_eq!(metrics.ingested, 3);
    assert_eq!(metrics.matched, 2);
    assert_eq!(result.count, 2);
    assert_eq!(result.avg, Some(15.0));
}
