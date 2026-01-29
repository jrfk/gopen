---
icon: lucide/terminal
---

# Usage Guide

Learn how to use `gopen` to quickly access Google Cloud Console services.

## Basic Syntax

```bash
gopen [OPTIONS] [SERVICE] [PROJECT_ID] [COMMAND]
```

## Opening Services

### Open with default project

```bash
# Open BigQuery (uses project from config or gcloud)
gopen bigquery

# Open Cloud Run
gopen run

# Open Storage
gopen storage
```

### Open with specific project

```bash
# Open BigQuery with specific project
gopen bigquery my-project-id

# Open Cloud Storage with project
gopen gcs production-project
```

### Using service aliases

Short aliases are available for common services:

```bash
gopen bq           # BigQuery
gopen gcs          # Cloud Storage
gopen cloudrun     # Cloud Run
gopen home         # Dashboard
```

Aliases are case-insensitive:

```bash
gopen BQ           # Works
gopen BigQuery     # Also works
gopen CLOUDRUN     # Works too
```

## Default Service

If no service is specified, the dashboard opens:

```bash
# Opens home dashboard
gopen
gopen my-project-id
```

## List Available Services

See all supported services:

```bash
gopen --list
```

Output:
```
List of supported services:
- bigquery
- run
- iam
- storage
- logs
- dashboard
```

## Open API Documentation

Open the official Google Cloud documentation for a service:

```bash
# Open Cloud Run documentation
gopen --open-api run

# Open BigQuery documentation
gopen --open-api bq
```

## Reopen Last Service

Quickly reopen the last service you accessed:

```bash
# Open a service
gopen bq my-project

# Later, reopen it
gopen last
```

The last service is saved to your config file automatically.

## Project ID Resolution

`gopen` resolves project IDs in the following priority order:

1. **Command line argument**: `gopen bq my-project` uses `my-project`
2. **Config file**: Default project from `~/.config/gopen/config.toml` (Linux) or `~/Library/Application Support/gopen/config.toml` (macOS)
3. **gcloud config**: Falls back to `gcloud config get-value project`

If no project is found, you'll see an error:

```
Error: Project ID not specified and not found in config or gcloud.
```

## Shell Completion

With shell completion installed, you can use Tab to:

**Complete service names:**
```bash
gopen bi<Tab>     # Completes to 'bigquery'
gopen gc<Tab>     # Completes to 'gcs'
```

**See all services:**
```bash
gopen <Tab><Tab>  # Shows all available services
```

**Complete project IDs (requires gcloud):**
```bash
gopen init
gopen generate-completion zsh > ~/.zsh/completions/_gopen
```

After that, `gopen <service> <Tab>` will suggest cached project IDs.

## Command Reference

### Flags

| Flag | Description | Example |
|------|-------------|---------|
| `--list` | List all supported services | `gopen --list` |
| `--open-api <SERVICE>` | Open API documentation | `gopen --open-api run` |
| `-h, --help` | Show help message | `gopen --help` |
| `-V, --version` | Show version | `gopen --version` |

### Subcommands

| Command | Description | Example |
|---------|-------------|---------|
| `last` | Reopen last service | `gopen last` |
| `init` | Initialize project cache for completion | `gopen init` |
| `generate-completion <SHELL>` | Generate shell completion | `gopen generate-completion zsh` |

## Examples

### Quick service access

```bash
# Jump to BigQuery in production project
gopen bq prod-project

# Check logs in staging
gopen logs staging-project

# View IAM settings
gopen iam my-project
```

### Working with multiple projects

```bash
# Development work
gopen run dev-project

# Check production status
gopen run prod-project

# Back to development
gopen last
```

### API documentation lookup

```bash
# Need to check Cloud Run API reference?
gopen --open-api run

# Storage API docs
gopen --open-api gcs
```

### Combining with other tools

```bash
# Get current gcloud project and open it
gopen bq $(gcloud config get-value project)

# Open service for project from environment variable
gopen run $GCP_PROJECT

# Script usage
for project in dev staging prod; do
  echo "Opening BigQuery for $project"
  gopen bq $project
  sleep 2
done
```

## Tips & Tricks

### Set a default project

Instead of typing project ID each time, set a default in your config file:

```toml
# ~/.config/gopen/config.toml (Linux)
# ~/Library/Application Support/gopen/config.toml (macOS)
default_project = "my-main-project"
```

Now `gopen bq` will use `my-main-project` automatically.

### Create shell aliases

Add to your `~/.bashrc` or `~/.zshrc`:

```bash
alias gbq='gopen bq'
alias grun='gopen run'
alias glogs='gopen logs'
```

### Use with tmux/screen

In tmux or screen sessions, `gopen` will still open your browser properly.

## Error Messages

Common errors and solutions:

| Error | Solution |
|-------|----------|
| `Unknown service name: 'xyz'` | Check `gopen --list` for valid services |
| `Project ID not specified` | Add project ID or set default in config |
| `Failed to open browser` | Check browser settings and permissions |
| `gcloud: command not found` | Install `gcloud` CLI or specify project explicitly |

## Next Steps

- [Configuration](configuration.md) - Configure default project and preferences
- [Services](services.md) - Full list of supported services with details
- [Development](development.md) - Build and customize gopen
