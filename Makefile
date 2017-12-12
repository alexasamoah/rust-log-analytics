.PHONY: fmt lint test bench run

fmt:
	cargo fmt

lint:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test

bench:
	cargo bench

run:
	cargo run -- --config config/default.toml
