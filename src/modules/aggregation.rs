use std::collections::BTreeMap;

use polars::prelude::*;
use serde::Serialize;

use crate::modules::parser::LogRecord;

#[derive(Debug, Clone, Serialize)]
pub struct AggregationResult {
    pub count: usize,
    pub avg: Option<f64>,
    pub p95: Option<f64>,
    pub p99: Option<f64>,
}

#[derive(Debug, Default)]
pub struct Aggregator {
    values: Vec<f64>,
}

impl Aggregator {
    pub fn push_record(&mut self, record: &LogRecord, metric_field: &str) {
        if let Some(v) = record.get_f64(metric_field) {
            self.values.push(v);
        }
    }

    pub fn compute(&mut self) -> AggregationResult {
        self.values
            .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let count = self.values.len();
        let avg = if count > 0 {
            Some(self.values.iter().sum::<f64>() / count as f64)
        } else {
            None
        };

        AggregationResult {
            count,
            avg,
            p95: percentile(&self.values, 95.0),
            p99: percentile(&self.values, 99.0),
        }
    }
}

pub fn to_dataframe(records: &[LogRecord]) -> polars::error::PolarsResult<DataFrame> {
    let mut columns: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for record in records {
        for (key, value) in &record.fields {
            columns
                .entry(key.clone())
                .or_default()
                .push(value.to_string().trim_matches('"').to_string());
        }
    }

    let series = columns
        .into_iter()
        .map(|(name, values)| Series::new(name.into(), values).into())
        .collect::<Vec<Column>>();

    DataFrame::new(series)
}

fn percentile(values: &[f64], pct: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let rank = ((pct / 100.0) * (values.len().saturating_sub(1)) as f64).round() as usize;
    values.get(rank).copied()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn computes_percentiles() {
        let mut agg = Aggregator::default();
        for i in 1..=100 {
            let mut map = BTreeMap::new();
            map.insert("latency".to_string(), serde_json::json!(i));
            agg.push_record(&LogRecord::new(map), "latency");
        }
        let result = agg.compute();
        assert_eq!(result.count, 100);
        assert_eq!(result.p95, Some(95.0));
        assert_eq!(result.p99, Some(99.0));
    }
}
