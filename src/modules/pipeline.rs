use std::sync::Arc;

use tokio::sync::{mpsc, Mutex};
use tracing::{debug, info};

use crate::modules::aggregation::{to_dataframe, AggregationResult, Aggregator};
use crate::modules::config::AppConfig;
use crate::modules::errors::Result;
use crate::modules::ingestion::{stream_lines, InputSource};
use crate::modules::parser::{parse_line, LogRecord};
use crate::modules::query::Query;

#[derive(Debug, Default, Clone)]
pub struct RuntimeMetrics {
    pub ingested: usize,
    pub parsed: usize,
    pub matched: usize,
}

pub async fn run_pipeline(config: &AppConfig) -> Result<(AggregationResult, RuntimeMetrics)> {
    config.validate()?;

    let source = if let Some(file) = &config.input.file {
        InputSource::File(file.clone())
    } else {
        InputSource::Stdin
    };

    let query = Query::parse(&config.query.filter);
    let (tx, mut rx) = mpsc::channel::<String>(4096);
    let metrics = Arc::new(Mutex::new(RuntimeMetrics::default()));
    let metrics_clone = Arc::clone(&metrics);

    let ingester = tokio::spawn(async move { stream_lines(source, tx).await });

    let mut aggregator = Aggregator::default();
    let mut matched_records: Vec<LogRecord> = Vec::new();

    while let Some(line) = rx.recv().await {
        {
            let mut m = metrics.lock().await;
            m.ingested += 1;
        }

        match parse_line(&line, config.input.format, &config.input.csv_headers) {
            Ok(record) => {
                {
                    let mut m = metrics.lock().await;
                    m.parsed += 1;
                }

                if query.matches(&record) {
                    {
                        let mut m = metrics.lock().await;
                        m.matched += 1;
                    }
                    aggregator.push_record(&record, &config.query.metric_field);
                    matched_records.push(record);
                }
            }
            Err(e) => debug!(error = %e, "failed to parse log line"),
        }
    }

    ingester.await.expect("ingestion task join failed")?;

    let result = aggregator.compute();
    if !matched_records.is_empty() {
        let frame = to_dataframe(&matched_records)?;
        info!(
            rows = frame.height(),
            cols = frame.width(),
            "polars dataframe materialized"
        );
    }

    let snapshot = metrics_clone.lock().await.clone();
    Ok((result, snapshot))
}
