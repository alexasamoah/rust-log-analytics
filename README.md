# rust-log-analytics

High-performance, production-grade streaming log analytics engine in Rust.

## Features

- Streaming ingestion from files or stdin
- Log parsing for JSON, CSV, Apache formats
- Tokio async pipeline
- SQL-like filtering query engine
- Aggregations: count, avg, p95, p99
- Columnar analytics materialization with Polars
- Real-time runtime metrics tracking
- Clap-based CLI
- TOML config support
- JSON and CSV output exports
- Structured tracing logs
- Unit tests, integration tests, and Criterion benchmarks

## Quick Start

```bash
cargo run -- --config config/default.toml
```

Or stream from stdin:

```bash
cat examples/sample.jsonl | cargo run -- --format json --filter "service=api" --metric-field latency
```

## Repository Structure

```text
rust-log-analytics
├── /.github/
│   └── /workflows/
│       └── ci.yml
├── /benches/
│   └── pipeline_bench.rs
├── /config/
│   └── default.toml
├── /docs/
│   └── architecture.md
├── /examples/
│   └── sample.jsonl
├── /src/
│   ├── /bin/
│   │   └── rust-log-analytics.rs
│   ├── /modules/
│   │   ├── aggregation.rs
│   │   ├── config.rs
│   │   ├── errors.rs
│   │   ├── ingestion.rs
│   │   ├── mod.rs
│   │   ├── output.rs
│   │   ├── parser.rs
│   │   ├── pipeline.rs
│   │   └── query.rs
│   └── lib.rs
├── /tests/
│   └── pipeline_integration.rs
├── .env.example
├── .gitignore
├── Cargo.toml
├── Dockerfile
├── LICENSE
├── Makefile
└── README.md
```
