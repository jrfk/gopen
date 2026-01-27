---
icon: lucide/code
---

# Development Guide

Learn how to build, test, and contribute to `gopen`.

## Prerequisites

- Rust 1.74 or later
- Git
- (Optional) `just` command runner
- (Optional) `cargo-tarpaulin` for test coverage

## Getting the Source

Clone the repository:

```bash
git clone https://github.com/jrfk/gopen.git
cd gopen
```

## Building

### Development Build

```bash
cargo build
# Binary: target/debug/gopen
```

### Release Build

```bash
cargo build --release
# Binary: target/release/gopen
```

### Using just

If you have `just` installed:

```bash
just build      # Development build
just release    # Release build
just install    # Install to cargo bin
```

## Running Tests

### All Tests

```bash
cargo test
```

Current test coverage: **91.23%** (102 tests)

### Test Coverage

Install `cargo-tarpaulin`:

```bash
cargo install cargo-tarpaulin
```

Generate coverage report:

```bash
cargo tarpaulin --out Html
# Opens: tarpaulin-report.html
```

### Running Specific Tests

```bash
# Run tests matching pattern
cargo test parse_service

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_cli_parse_alias_bq
```

## Code Quality

### Linting

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Must pass with zero warnings for PR acceptance.

### Formatting

```bash
cargo fmt

# Check formatting
cargo fmt -- --check
```

## Project Structure

```
gopen/
├── src/
│   └── main.rs           # All source code (single-file binary)
├── docs/
│   ├── en/               # English docs source
│   └── ja/               # Japanese docs source
├── site/                 # Generated docs (English)
│   └── ja/               # Generated docs (Japanese)
├── tests/                # Integration tests (if added)
├── Cargo.toml           # Dependencies and metadata
├── Cargo.lock           # Dependency versions
├── justfile             # Task runner config
└── README.md            # Project overview
```

### Source Code Organization

The entire application is in `src/main.rs`:

- **CLI Definition** (lines 13-35): `clap` argument parsing
- **Service Enum** (lines 49-81): Service definitions and paths
- **Config** (lines 83-87): Configuration structure
- **Main Logic** (lines 89-188): Command dispatch and execution
- **Helper Functions** (lines 190-250): URL building, config I/O
- **Tests** (lines 278+): Unit and integration tests

## Adding a New Service

### Step 1: Add to Service Enum

```rust
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum Service {
    Bigquery,
    Run,
    // ... existing services
    Compute,  // Add here
}
```

### Step 2: Add Path Mapping

```rust
impl Service {
    fn path(&self) -> &'static str {
        match self {
            // ... existing mappings
            Service::Compute => "compute/instances",  // Add here
        }
    }
}
```

### Step 3: Add API URL

```rust
fn api_url(&self) -> &'static str {
    match self {
        // ... existing URLs
        Service::Compute => "https://cloud.google.com/compute/docs",  // Add here
    }
}
```

### Step 4: Add to Service List

```rust
fn all_services() -> Vec<&'static str> {
    vec![
        "bigquery", "run", "iam", "storage", "logs", "dashboard",
        "compute"  // Add here
    ]
}
```

### Step 5: Add Aliases (if any)

```rust
fn parse_service_arg(name: &str) -> Result<Service, String> {
    match name.to_lowercase().as_str() {
        // ... existing mappings
        "compute" | "gce" => Ok(Service::Compute),  // Add here
        _ => Err(format!("Unknown service...")),
    }
}
```

### Step 6: Add Tests

```rust
#[test]
fn test_parse_service_name_compute() {
    let result = parse_service_name("compute");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Service::Compute);
}

#[test]
fn test_parse_service_name_alias_gce() {
    let result = parse_service_name("gce");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Service::Compute);
}

#[test]
fn test_service_path_compute() {
    assert_eq!(Service::Compute.path(), "compute/instances");
}
```

### Step 7: Run Tests

```bash
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt
```

## Development Workflow

### 1. Create a Branch

```bash
git checkout -b feature/add-compute-engine
```

### 2. Make Changes

Follow the coding guidelines below.

### 3. Test Locally

```bash
# Run tests
cargo test

# Check linting
cargo clippy --all-targets --all-features -- -D warnings

# Format code
cargo fmt

# Test coverage
cargo tarpaulin
```

### 4. Try It Out

```bash
cargo run -- compute my-project
cargo run -- --list
cargo run -- --help
```

### 5. Commit Changes

```bash
git add src/main.rs
git commit -m "feat: add Compute Engine service"
```

Follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation
- `test:` Tests
- `refactor:` Code refactoring
- `chore:` Maintenance

### 6. Push and Create PR

```bash
git push origin feature/add-compute-engine
```

Then create a pull request on GitHub.

## Coding Guidelines

### General Principles

- **Immutability**: Use immutable patterns, avoid mutation
- **Error Handling**: Use `anyhow::Result` with context
- **No Panics**: Handle errors gracefully
- **Clear Names**: Descriptive function and variable names
- **Comments**: Document complex logic in English

### Code Style

- Follow Rust 2024 idioms
- 4-space indentation (handled by `rustfmt`)
- snake_case for functions/variables
- UpperCamelCase for types/enums
- Maximum 100 characters per line

### Testing Requirements

- Add tests for all new functionality
- Maintain 80%+ test coverage
- Test both success and error cases
- Use descriptive test names

Example:

```rust
#[test]
fn test_parse_service_name_with_valid_alias() {
    // Test description here
    let result = parse_service_name("bq");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Service::Bigquery);
}
```

## Continuous Integration

All pull requests must pass:

1. **Build**: `cargo build`
2. **Tests**: `cargo test`
3. **Linting**: `cargo clippy --all-targets --all-features -- -D warnings`
4. **Formatting**: `cargo fmt -- --check`

CI runs on:
- Ubuntu latest
- Check `.github/workflows/ci.yml` for details

## Release Process

Releases are automated via GitHub Actions:

### Creating a Release

1. Update version in `Cargo.toml`:
   ```toml
   version = "0.2.0"
   ```

2. Commit and tag:
   ```bash
   git add Cargo.toml
   git commit -m "chore: bump version to 0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

3. GitHub Actions will:
   - Build for macOS (x86_64, arm64)
   - Build for Linux (x86_64, aarch64)
   - Build for Windows (x86_64)
   - Create GitHub release
   - Attach binary artifacts

## Documentation

### Building Docs Locally

Install `zensical`:

```bash
# Using uvx (recommended)
uvx zensical serve

# Or install globally
pip install zensical
zensical serve
```

Visit `http://localhost:8000`

### Updating Docs

1. Edit files in `docs/en/` or `docs/ja/`
2. Run `uvx zensical serve` to preview
3. Run `uvx zensical build` to generate `site/` (English)
4. Run `uvx zensical build -f zensical.ja.toml` to generate `site/ja/` (Japanese)
5. Commit `docs/` only (generated `site/` is ignored)

Docs are auto-deployed to GitHub Pages on push to `main`.

## Debugging

### Enable Rust Backtrace

```bash
RUST_BACKTRACE=1 cargo run -- bq my-project
```

### Debug Build with Symbols

```bash
cargo build
lldb target/debug/gopen
# or
rust-gdb target/debug/gopen
```

### Print Debugging

Add temporary debug output:

```rust
eprintln!("DEBUG: project_id = {:?}", project_id);
```

## Performance

### Benchmarking Startup Time

```bash
time target/release/gopen --version
```

Goal: < 100ms

### Profiling

Using `cargo-flamegraph`:

```bash
cargo install flamegraph
cargo flamegraph -- bq my-project
```

## Getting Help

- **GitHub Issues**: [github.com/jrfk/gopen/issues](https://github.com/jrfk/gopen/issues)
- **Pull Requests**: [github.com/jrfk/gopen/pulls](https://github.com/jrfk/gopen/pulls)
- **Discussions**: [github.com/jrfk/gopen/discussions](https://github.com/jrfk/gopen/discussions)

## License

By contributing to `gopen`, you agree that your contributions will be licensed under the MIT License.

## Next Steps

- Read the [source code](https://github.com/jrfk/gopen/blob/main/src/main.rs)
- Check [open issues](https://github.com/jrfk/gopen/issues)
- Review [pull requests](https://github.com/jrfk/gopen/pulls)
- Join the discussion!
