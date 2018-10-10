# Architecture

- ingestion module: async line streaming from file/stdin using Tokio.
- parser module: JSON, CSV, and Apache line parsing into `LogRecord`.
- query engine: SQL-like filtering with comparison operators.
- aggregation engine: count, avg, p95, p99 over configurable numeric field.
- streaming pipeline: orchestration and runtime metrics.
- CLI layer: clap-based binary and config loading.
- output formatter: JSON/CSV rendering and writing.
