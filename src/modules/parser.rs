use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::modules::errors::{LogAnalyticsError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogRecord {
    pub fields: BTreeMap<String, serde_json::Value>,
}

impl LogRecord {
    pub fn new(fields: BTreeMap<String, serde_json::Value>) -> Self {
        Self { fields }
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.fields.get(key).and_then(|value| match value {
            serde_json::Value::Number(n) => n.as_f64(),
            serde_json::Value::String(s) => s.parse::<f64>().ok(),
            _ => None,
        })
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.fields.get(key).and_then(serde_json::Value::as_str)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Eq, PartialEq)]
pub enum LogFormat {
    Json,
    Csv,
    Apache,
}

impl std::str::FromStr for LogFormat {
    type Err = LogAnalyticsError;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "csv" => Ok(Self::Csv),
            "apache" => Ok(Self::Apache),
            other => Err(LogAnalyticsError::UnsupportedFormat(other.to_string())),
        }
    }
}

pub fn parse_line(line: &str, format: LogFormat, csv_headers: &[String]) -> Result<LogRecord> {
    match format {
        LogFormat::Json => parse_json(line),
        LogFormat::Csv => parse_csv(line, csv_headers),
        LogFormat::Apache => parse_apache(line),
    }
}

fn parse_json(line: &str) -> Result<LogRecord> {
    let value: serde_json::Value = serde_json::from_str(line)?;
    let object = value
        .as_object()
        .ok_or_else(|| LogAnalyticsError::Parse("json line must be an object".to_string()))?;
    Ok(LogRecord::new(object.clone().into_iter().collect()))
}

fn parse_csv(line: &str, headers: &[String]) -> Result<LogRecord> {
    let mut map = BTreeMap::new();
    for (idx, column) in line.split(',').enumerate() {
        let key = headers
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("col_{idx}"));
        map.insert(key, infer_value(column.trim()));
    }
    Ok(LogRecord::new(map))
}

fn parse_apache(line: &str) -> Result<LogRecord> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 9 {
        return Err(LogAnalyticsError::Parse(
            "apache line does not have expected fields".to_string(),
        ));
    }

    let mut map = BTreeMap::new();
    map.insert(
        "ip".to_string(),
        serde_json::Value::String(parts[0].to_string()),
    );
    map.insert(
        "method".to_string(),
        serde_json::Value::String(parts[5].trim_matches('"').to_string()),
    );
    map.insert(
        "path".to_string(),
        serde_json::Value::String(parts[6].to_string()),
    );
    map.insert("status".to_string(), infer_value(parts[8]));

    if let Some(bytes) = parts.get(9) {
        map.insert("bytes".to_string(), infer_value(bytes.trim_matches('"')));
    }

    Ok(LogRecord::new(map))
}

fn infer_value(raw: &str) -> serde_json::Value {
    if let Ok(v) = raw.parse::<i64>() {
        return serde_json::Value::Number(v.into());
    }

    if let Ok(v) = raw.parse::<f64>() {
        if let Some(num) = serde_json::Number::from_f64(v) {
            return serde_json::Value::Number(num);
        }
    }

    serde_json::Value::String(raw.trim_matches('"').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_json_line() {
        let rec = parse_line(
            "{\"latency\": 10, \"service\": \"api\"}",
            LogFormat::Json,
            &[],
        )
        .unwrap();
        assert_eq!(rec.get_f64("latency"), Some(10.0));
        assert_eq!(rec.get_str("service"), Some("api"));
    }
}
