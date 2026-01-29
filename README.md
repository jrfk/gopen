# gopen

[![CI](https://github.com/jrfk/gopen/actions/workflows/ci.yml/badge.svg)](https://github.com/jrfk/gopen/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

**Fast CLI tool to open Google Cloud Console services**

`gopen` is a Rust-based command-line tool that lets you quickly open Google Cloud Console services from your terminal. No more clicking through web interfaces—just type a command and jump directly to the service you need.

[📖 Documentation](https://jrfk.github.io/gopen/) | [日本語ドキュメント](https://jrfk.github.io/gopen/ja/)

## ✨ Features

- ⚡ **Fast**: Snappy startup for quick jumps
- 🚀 **Service Aliases**: Use short names like `bq` for BigQuery, `gcs` for Cloud Storage
- ⚙️ **Smart Project Detection**: Automatically resolves project ID from config or `gcloud`
- 🔁 **Last Service**: Quickly reopen your last accessed service
- 📖 **API Docs**: Open service documentation with a single command
- 🧭 **Service Discovery**: `Tab` or `gopen --list` to browse services
- 🐚 **Shell Completion**: `Tab` completes services; run `gopen init` to enable project ID completion
- 📦 **Cross-Platform**: Works on macOS, Linux, and Windows

## 🚀 Quick Start

### Installation

**Homebrew (macOS/Linux)**

```bash
brew install jrfk/tap/gopen
```

**From GitHub Releases (Recommended)**

```bash
# macOS
curl -LO https://github.com/jrfk/gopen/releases/latest/download/gopen-macos-$(uname -m).tar.gz
tar -xzf gopen-macos-$(uname -m).tar.gz
sudo mv gopen /usr/local/bin/

# Linux
curl -LO https://github.com/jrfk/gopen/releases/latest/download/gopen-linux-$(uname -m).tar.gz
tar -xzf gopen-linux-$(uname -m).tar.gz
sudo mv gopen /usr/local/bin/
```

**From Source (Cargo)**

```bash
cargo install gopen
```

### Usage

```bash
# Open BigQuery with project from config/gcloud
gopen bq

# Open Cloud Storage with specific project
gopen gcs my-project-id

# List supported services
gopen --list

# Open API documentation
gopen --open-api run

# Reopen last service
gopen last
```

Tip: use `gopen --list` or `Tab` to see services. Run `gopen init` once to enable project ID completion.

### Shell Completion

```bash
# Zsh
mkdir -p ~/.zsh/completions
gopen generate-completion zsh > ~/.zsh/completions/_gopen
autoload -U compinit && compinit

# Bash
gopen generate-completion bash | sudo tee /etc/bash_completion.d/gopen

# Fish
mkdir -p ~/.config/fish/completions
gopen generate-completion fish > ~/.config/fish/completions/gopen.fish
```

For project ID completion, run `gopen init` once to cache IDs.

## 📋 Supported Services

| Service | Command | Aliases |
|---------|---------|---------|
| BigQuery | `gopen bigquery` | `bq` |
| Cloud Run | `gopen run` | `cloudrun` |
| IAM & Admin | `gopen iam` | - |
| Cloud Storage | `gopen storage` | `gcs` |
| Cloud Logging | `gopen logs` | - |
| Dashboard | `gopen dashboard` | `home` |

All service names and aliases are case-insensitive.

## ⚙️ Configuration

Default project can be configured in:
- **Linux**: `~/.config/gopen/config.toml`
- **macOS**: `~/Library/Application Support/gopen/config.toml`
- **Windows**: `%APPDATA%\gopen\config.toml`

```toml
default_project = "my-gcp-project"
```

## 🛠️ Development

```bash
# Clone repository
git clone https://github.com/jrfk/gopen.git
cd gopen

# Build
cargo build

# Run tests
cargo test

# Optional: coverage
cargo tarpaulin

# Lint
cargo clippy --all-targets --all-features -- -D warnings

# Format
cargo fmt
```

## 📚 Documentation

Full documentation is available at:
- **English**: https://jrfk.github.io/gopen/
- **日本語**: https://jrfk.github.io/gopen/ja/

Topics covered:
- [Installation Guide](https://jrfk.github.io/gopen/installation/)
- [Usage Guide](https://jrfk.github.io/gopen/usage/)
- [Configuration](https://jrfk.github.io/gopen/configuration/)
- [Supported Services](https://jrfk.github.io/gopen/services/)
- [Development Guide](https://jrfk.github.io/gopen/development/)

## 🤝 Contributing

Contributions are welcome! Please see the [Development Guide](https://jrfk.github.io/gopen/development/) for details.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

MIT License - see [LICENSE](LICENSE) for details.

## 🙏 Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- CLI powered by [clap](https://github.com/clap-rs/clap)
- Documentation built with [Zensical](https://zensical.org/)
