.PHONY: check fmt run preview
fmt:
	cargo fmt --all
check:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace
run:
	cargo run --release -p probe
preview:
	scripts/make-preview.sh
