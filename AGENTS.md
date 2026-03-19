# Agent Guidelines for vllm-launcher

This document provides guidelines for AI agents working in this repository.

## Project Overview

- **Language**: Rust (2024 edition)
- **Workspace**: Multi-crate Cargo workspace with 6 packages
- **Crates**: vllm-core, vllm-config, vllm-model, vllm-docker, vllm-ui, vllm-cli

## Build Commands

```bash
# Build entire workspace
cargo build

# Build release
cargo build --release

# Build specific crate
cargo build -p vllm-cli

# Watch mode (requires cargo-watch)
cargo watch -x build
```

## Docker Multi-Platform Builds

A multi-stage Dockerfile is provided at the workspace root for cross-platform builds.

```bash
# Build a specific target platform
docker build --target linux-amd64 -t vllm-launcher:linux-amd64 .
docker build --target linux-arm64 -t vllm-launcher:linux-arm64 .
docker build --target windows-amd64 -t vllm-launcher:windows-amd64 .
docker build --target macos-amd64 -t vllm-launcher:macos-amd64 .
docker build --target macos-arm64 -t vllm-launcher:macos-arm64 .

# Build all targets (produces all platform images)
docker build -t vllm-launcher:latest .

# With docker-buildx for native performance
docker buildx create --driver docker-container
docker buildx build --platform linux/amd64,linux/arm64,windows/amd64,darwin/amd64,darwin/arm64 -t vllm-launcher:latest .
```

**Available Targets:** `linux-amd64`, `linux-arm64`, `windows-amd64`, `macos-amd64`, `macos-arm64`

**Runtime Images:** Linux uses distroless/cc-debian12, Windows uses nanoserver:ltsc2022, macOS uses debian:bookworm-slim

## Linting & Formatting

```bash
# Run clippy lints
cargo clippy
cargo clippy -- -D warnings  # Strict mode

# Auto-fix some clippy suggestions
cargo clippy --fix -allow-dirty

# Format code
cargo fmt
cargo fmt -- --check  # Check without modifying

# Check for unused dependencies
cargo udeps
```

## Testing

Tests are embedded inline within source files using `#[cfg(test)]` modules pattern.

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p vllm-core

# Run specific test by name
cargo test test_core_error_display
cargo test test_yaml_parse

# Run tests with output
cargo test -- --nocapture

# Run doc tests
cargo test --doc

# Run tests and rebuild only changed files
cargo test --no-run  # First compilation
cargo test --changed-lib  # Rebuild changed only

# Show test coverage
cargo tarpaulin
```

Run a single test: `cargo test test_function_name`

## Code Style Guidelines

### Formatting

- Follow standard Rust formatting (run `cargo fmt` before committing)
- Use 4-space indentation
- Maximum line length: 100 characters
- Use trailing commas in multi-line expressions

### Imports

- Group imports statements using standard library ordering:
  1. Standard library (`std`, `core`)
  2. External crates
  3. Local crate modules (`crate::`, `super::`)
- Use absolute paths for external crates (`vllm_core::`, `serde::`)
- Prefer structural grouping over alphabetical sorting

```rust
// Good
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use vllm_core::{Config, ModelBackend, ModelProfile};

use crate::types::MyLocalModule;

// Bad - mixed order and inconsistent grouping
use vllm_core::ModelProfile;
use std::collections::HashMap;
use serde::Serialize;
```

### Naming Conventions

- **Types/Traits/Enum**: PascalCase (`AppSettings`, `ModelBackend`)
- **Functions/Methods**: snake_case (`get_by_index`, `from_file`)
- **Variables/Fields**: snake_case (`container_name`, `gpu_util`)
- **Constants**: SCREAMING_SNAKE_CASE for const items, snake_case for const generics
- **Traits bounds**: Use adjective form where applicable (`Clone`, `Send`)

### Type Annotations

- Always use explicit return types for public functions
- Prefer type inference for private helper functions
- Use generic type parameters bounds explicitly
- Prefer Result types over exceptions

```rust
// Good
pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, CoreError> { ... }

// Avoid
pub fn from_file(path: &str) -> Result<Self, CoreError> { ... }
```

### Error Handling

- Use `thiserror` for defining error enums with `#[derive(Error)]`
- Implement `From` conversions for error propagation
- Define a crate-level result alias: `pub type Result<T> = std::result::Result<T, Error>;`

```rust
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, CoreError>;

impl From<serde_json::Error> for CoreError {
    fn from(e: serde_json::Error) -> Self {
        CoreError::Config(e.to_string())
    }
}
```

### Documentation

- Use doc comments (`///`) for public API
- Module-level docs for major modules purpose
- Document error variants with `#[error(...)]` format

### Serialization

- Use `#[derive(Serialize, Deserialize, Debug)]` for serializable structs
- Use `serde(rename = "...")` for field mapping
- Default values via `#[serde(default = "function")]` with standalone functions

### Testing Patterns

- Place tests in `#[cfg(test)]` module nested in parent module
- Use `use super::*` to import items under test
- Test one behavior per test function
- Include descriptive assertion messages when helpful

### Unsafe Code

- Avoid unsafe code unless absolutely necessary
- If used, add safety comments explaining invariants

### Dependencies

- Prefer workspace-defined dependencies from root `Cargo.toml`
- Keep dev-dependencies minimal
- Use `anyhow` for application error handling, `thiserror` for library errors