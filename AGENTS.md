# Repository Guidelines

## Project Structure & Module Organization
- `src/main.rs`: Single binary entry point; houses CLI definitions, service routing, config handling, and shell invocations. Add new services or flags by extending the `Service` enum and clap configuration in this file.
- `docs/spec.md`: Product and feature requirements; keep changes aligned with this spec when evolving behavior.
- `Cargo.toml` / `Cargo.lock`: Crate metadata and dependency pins; update via Cargo commands, not manual edits.
- Configuration is written to `~/.config/gopen/config.toml` (default project ID and last opened service). Avoid persisting test artifacts there.

## Build, Test, and Development Commands
- `cargo fmt`: Format sources with default rustfmt; run before sending PRs.
- `cargo clippy --all-targets --all-features -- -D warnings`: Lint for common pitfalls; treat warnings as errors.
- `cargo test`: Execute unit and integration tests (none yet; add coverage with new logic).
- `cargo run -- --list` / `cargo run -- --open-api run` / `cargo run -- run my-project`: Typical manual checks for CLI behavior.
- For release builds: `cargo build --release`; artifacts land in `target/release/gopen`.

## Coding Style & Naming Conventions
- Follow standard Rust 2024 defaults: 4-space indentation, snake_case for functions/variables, UpperCamelCase for types/enums.
- Keep user-facing text localized as appropriate; code comments and docstrings stay in English.
- Prefer early returns with `anyhow::Result` and `Context` for actionable errors.
- When adding services, update `Service`, its `path`/`api_url` mappings, `all_services`, and `parse_service_name` together to keep behavior consistent.

## Testing Guidelines
- Place unit tests in `mod tests` blocks within the same file; name tests descriptively (e.g., `opens_default_dashboard`, `parses_aliases`).
- Mock external commands where possible; avoid requiring local `gcloud` during tests unless explicitly documented.
- Add regression tests alongside new behaviors; run `cargo test` and `cargo clippy` before pushing.

## Commit & Pull Request Guidelines
- Commits: short, imperative English subject lines (`Add`, `Fix`, `Refactor`), ~72 chars, with optional body for context or rationale.
- PRs: include a concise summary of behavior changes, steps to validate (commands run), and linked issues if applicable. Add screenshots only when behavior is user-visible.
- Keep commits focused; prefer small, reviewable changes over large batches.

## Security & Configuration Tips
- Never commit real project IDs, credentials, or local config files; `.config/gopen` contents stay local.
- Ensure `gcloud` is available on PATH when exercising project detection; document alternatives or fallbacks if adding new external dependencies.
- Handle config read/write failures defensively; preserve user data and prefer informative errors over silent defaults.

## Active Technologies
- Rust 2024 (MSRV 1.74+) + clap, clap_complete, anyhow, open, toml, serde, dirs (001-sync-gopen-spec)
- Files (`~/.config/gopen/config.toml`, `~/.cache/gopen/projects.json`) (001-sync-gopen-spec)

## Recent Changes
- 001-sync-gopen-spec: Added Rust 2024 (MSRV 1.74+) + clap, clap_complete, anyhow, open, toml, serde, dirs
