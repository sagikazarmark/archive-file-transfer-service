.PHONY: build build-wasm test deploy clean fmt clippy

# Build for native target
build:
	cargo build --release

# Build for WASM/Cloudflare Workers
build-wasm:
	worker-build --release

# Build optimized WASM
build-wasm-opt:
	cargo build --target wasm32-unknown-unknown --release
	wasm-opt -Oz -o target/wasm32-unknown-unknown/release/file_transfer_service_opt.wasm \
		target/wasm32-unknown-unknown/release/file_transfer_service.wasm

# Run tests
test:
	cargo test

# Deploy to Cloudflare Workers
deploy: build-wasm
	wrangler deploy

# Deploy to production
deploy-prod: build-wasm
	wrangler deploy --env production

# Clean build artifacts
clean:
	cargo clean
	rm -rf build/
	rm -rf .wrangler/

# Format code
fmt:
	cargo fmt

# Run clippy
clippy:
	cargo clippy -- -D warnings

# Check WASM compatibility
check-wasm:
	cargo check --target wasm32-unknown-unknown

# Run example client
example:
	cargo run --example client

# Watch for changes and rebuild
watch:
	cargo watch -x 'build --release'

# Development with Restate
dev-restate:
	restate-server &
	cargo build --release
	restate deployments register http://localhost:9080

# Set up development environment
setup:
	rustup target add wasm32-unknown-unknown
	cargo install worker-build
	cargo install cargo-watch

# Run all checks before committing
pre-commit: fmt clippy test check-wasm
	@echo "All checks passed!"

# Show help
help:
	@echo "Available targets:"
	@echo "  build          - Build for native target"
	@echo "  build-wasm     - Build for WASM/Cloudflare Workers"
	@echo "  build-wasm-opt - Build optimized WASM"
	@echo "  test           - Run tests"
	@echo "  deploy         - Deploy to Cloudflare Workers (dev)"
	@echo "  deploy-prod    - Deploy to production"
	@echo "  clean          - Clean build artifacts"
	@echo "  fmt            - Format code"
	@echo "  clippy         - Run clippy linter"
	@echo "  check-wasm     - Check WASM compatibility"
	@echo "  example        - Run example client"
	@echo "  watch          - Watch and rebuild on changes"
	@echo "  dev-restate    - Start Restate development environment"
	@echo "  setup          - Set up development environment"
	@echo "  pre-commit     - Run all checks before committing"
