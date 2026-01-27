---
icon: lucide/zap
---

# gopen

**Fast CLI tool to open Google Cloud Console services**

`gopen` is a Rust-based command-line tool that lets you quickly open Google Cloud Console services from your terminal. No more clicking through web interfaces—just type a command and jump directly to the service you need.

## Features

- **:zap: Fast**: Sub-100ms startup time
- **:rocket: Service Aliases**: Use short names like `bq` for BigQuery, `gcs` for Cloud Storage
- **:gear: Smart Project Detection**: Automatically resolves project ID from config or `gcloud`
- **:repeat: Last Service**: Quickly reopen your last accessed service
- **:book: API Docs**: Open service documentation with a single command
- **:shell: Shell Completion**: Tab completion for services and project IDs
- **:package: Cross-Platform**: Works on macOS, Linux, and Windows

## Quick Start

### Installation

=== "Homebrew (macOS/Linux)"

    ```bash
    # Coming soon
    brew install gopen
    ```

=== "Cargo"

    ```bash
    cargo install gopen
    ```

=== "From Release"

    Download the latest release for your platform:

    ```bash
    # macOS
    tar -xzf gopen-macos-$(uname -m).tar.gz
    sudo mv gopen /usr/local/bin/

    # Linux
    tar -xzf gopen-linux-$(uname -m).tar.gz
    sudo mv gopen /usr/local/bin/
    ```

### Basic Usage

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

## Why gopen?

Working with Google Cloud Platform often involves switching between different services in the console. Instead of:

1. Opening your browser
2. Navigating to console.cloud.google.com
3. Finding the right service
4. Selecting the correct project

Just type:

```bash
gopen run my-project
```

And you're there. :tada:

## Next Steps

- [Installation Guide](installation.md) - Detailed installation instructions
- [Usage Guide](usage.md) - Learn all available commands and options
- [Configuration](configuration.md) - Set up default projects and preferences
- [Services](services.md) - See all supported GCP services
- [Development](development.md) - Contributing to gopen

## License

MIT License - see [LICENSE](https://github.com/jrfk/gopen/blob/main/LICENSE) for details.
