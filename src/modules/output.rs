use std::io::Write;

use crate::modules::aggregation::AggregationResult;
use crate::modules::errors::Result;

pub fn render_to_json(result: &AggregationResult) -> Result<String> {
    Ok(serde_json::to_string_pretty(result)?)
}

pub fn render_to_csv(result: &AggregationResult) -> Result<String> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.write_record(["count", "avg", "p95", "p99"])?;
    writer.write_record([
        result.count.to_string(),
        result.avg.map(|v| v.to_string()).unwrap_or_default(),
        result.p95.map(|v| v.to_string()).unwrap_or_default(),
        result.p99.map(|v| v.to_string()).unwrap_or_default(),
    ])?;
    let data = String::from_utf8(
        writer
            .into_inner()
            .map_err(csv::IntoInnerError::into_error)?,
    )
    .map_err(|e| crate::modules::errors::LogAnalyticsError::Parse(e.to_string()))?;
    Ok(data)
}

pub fn write_output(out: &str, destination: Option<&std::path::Path>) -> Result<()> {
    if let Some(path) = destination {
        std::fs::write(path, out)?;
    } else {
        let mut stdout = std::io::stdout().lock();
        stdout.write_all(out.as_bytes())?;
        stdout.write_all(b"\n")?;
    }
    Ok(())
}
