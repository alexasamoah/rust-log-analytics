use criterion::{criterion_group, criterion_main, Criterion};
use rust_log_analytics::modules::aggregation::Aggregator;
use rust_log_analytics::modules::parser::LogRecord;
use std::collections::BTreeMap;

fn aggregation_bench(c: &mut Criterion) {
    c.bench_function("aggregate 10k records", |b| {
        b.iter(|| {
            let mut agg = Aggregator::default();
            for i in 0..10_000 {
                let mut map = BTreeMap::new();
                map.insert("latency".to_string(), serde_json::json!(i % 1000));
                agg.push_record(&LogRecord::new(map), "latency");
            }
            let _ = agg.compute();
        })
    });
}

criterion_group!(benches, aggregation_bench);
criterion_main!(benches);
