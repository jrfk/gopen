---
icon: lucide/settings
---

# Configuration

Configure `gopen` to match your workflow.

## Config File Location

The config file is automatically created at:

- **Linux**: `~/.config/gopen/config.toml`
- **macOS**: `~/Library/Application Support/gopen/config.toml`
- **Windows**: `%APPDATA%\gopen\config.toml`

## Config File Format

The config file uses TOML format:

```toml
default_project = "my-gcp-project"
last_service = "Bigquery"
```

## Configuration Options

### Default Project

Set a default project to avoid typing it every time:

```toml
default_project = "production-project"
```

With this setting:

```bash
gopen bq              # Uses 'production-project'
gopen run             # Uses 'production-project'
gopen gcs dev-proj    # Override with 'dev-proj'
```

### Last Service

The last service you opened is automatically saved:

```toml
last_service = "Storage"
```

This enables the `gopen last` command to reopen your previous service.

!!! note
    This field is automatically managed by `gopen`. You don't need to edit it manually.

## Creating the Config File

The config file is created automatically the first time you run `gopen`.

To create it manually:

=== "Linux"

    ```bash
    mkdir -p ~/.config/gopen
    cat > ~/.config/gopen/config.toml << EOF
    default_project = "your-project-id"
    EOF
    ```

=== "macOS"

    ```bash
    mkdir -p ~/Library/Application\ Support/gopen
    cat > ~/Library/Application\ Support/gopen/config.toml << EOF
    default_project = "your-project-id"
    EOF
    ```

=== "Windows"

    ```powershell
    New-Item -ItemType Directory -Force -Path "$env:APPDATA\gopen"
    Set-Content "$env:APPDATA\gopen\config.toml" 'default_project = "your-project-id"'
    ```

## Project Resolution Order

When you run `gopen` without specifying a project ID, it searches in this order:

1. **Command line argument** (highest priority)
   ```bash
   gopen bq explicit-project
   ```

2. **Config file** (`default_project`)
   ```toml
   default_project = "config-project"
   ```

3. **gcloud CLI** (lowest priority)
   ```bash
   gcloud config get-value project
   ```

If none are found, you'll get an error.

## Multiple Projects Workflow

### Option 1: Override default project

Set your most common project as default:

```toml
default_project = "production-project"
```

Then override for other projects:

```bash
gopen bq                    # production-project
gopen run dev-project       # dev-project
gopen storage staging-proj  # staging-proj
```

### Option 2: Use gcloud config

Switch projects using `gcloud`:

```bash
gcloud config set project dev-project
gopen bq  # Uses dev-project

gcloud config set project prod-project
gopen bq  # Uses prod-project
```

### Option 3: Shell environment variables

Set project in your shell session:

```bash
export GCP_PROJECT=dev-project
gopen bq $GCP_PROJECT
```

### Option 4: Shell aliases

Create aliases for different projects:

```bash
# In ~/.bashrc or ~/.zshrc
alias gopen-dev='gopen bq dev-project'
alias gopen-staging='gopen bq staging-project'
alias gopen-prod='gopen bq production-project'
```

## Advanced Configuration

### Per-Directory Config (Future Feature)

*Coming soon: Support for `.gopen.toml` in project directories*

### Environment Variable Override (Future Feature)

*Coming soon: `GOPEN_PROJECT` environment variable*

## Viewing Current Config

Display your current configuration:

=== "Linux"

    ```bash
    cat ~/.config/gopen/config.toml
    ```

=== "macOS"

    ```bash
    cat ~/Library/Application\ Support/gopen/config.toml
    ```

=== "Windows"

    ```powershell
    Get-Content "$env:APPDATA\gopen\config.toml"
    ```

## Resetting Configuration

To reset to defaults, delete the config file:

=== "Linux"

    ```bash
    rm ~/.config/gopen/config.toml
    ```

=== "macOS"

    ```bash
    rm ~/Library/Application\ Support/gopen/config.toml
    ```

=== "Windows"

    ```powershell
    Remove-Item "$env:APPDATA\gopen\config.toml"
    ```

The file will be recreated automatically next time you use `gopen`.

## Troubleshooting

### Config file not being read

1. Check file location is correct for your OS
2. Verify TOML syntax is valid
3. Check file permissions (should be readable)

### Wrong project being used

Run these commands to debug:

```bash
# Check config file
cat ~/.config/gopen/config.toml  # Linux
cat ~/Library/Application\ Support/gopen/config.toml  # macOS

# Check gcloud default
gcloud config get-value project

# Always specify project explicitly
gopen bq my-project-id
```

### Cannot write config file

Ensure the directory exists and is writable:

```bash
# Linux
mkdir -p ~/.config/gopen
chmod 755 ~/.config/gopen

# macOS
mkdir -p ~/Library/Application\ Support/gopen
chmod 755 ~/Library/Application\ Support/gopen
```

## Example Configurations

### Simple single-project setup

```toml
default_project = "my-only-project"
```

### Multi-environment setup

Use shell aliases with different projects:

```bash
# ~/.bashrc or ~/.zshrc
alias gopen-dev='gopen'
alias gopen-staging='f(){ gopen "$1" staging-project; }; f'
alias gopen-prod='f(){ gopen "$1" production-project; }; f'
```

Then use:

```bash
gopen-dev bq        # Uses default from config
gopen-staging bq    # Forces staging-project
gopen-prod bq       # Forces production-project
```

## Next Steps

- [Services](services.md) - See all supported GCP services
- [Usage Guide](usage.md) - Learn all commands and options
- [Development](development.md) - Customize and extend gopen
