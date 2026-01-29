---
icon: lucide/download
---

# Installation

Multiple installation methods are available for `gopen`.

## Prerequisites

- macOS, Linux, or Windows
- For shell completion: bash, zsh, fish, powershell, or elvish

## Installation Methods

### From GitHub Releases (Recommended)

Download pre-built binaries from the [latest release](https://github.com/jrfk/gopen/releases):

=== "macOS"

    ```bash
    # Download for your architecture (arm64 or x86_64)
    curl -LO https://github.com/jrfk/gopen/releases/latest/download/gopen-macos-$(uname -m).tar.gz

    # Extract
    tar -xzf gopen-macos-$(uname -m).tar.gz

    # Move to PATH
    sudo mv gopen /usr/local/bin/

    # Verify installation
    gopen --version
    ```

=== "Linux"

    ```bash
    # Download for your architecture (x86_64 or aarch64)
    curl -LO https://github.com/jrfk/gopen/releases/latest/download/gopen-linux-$(uname -m).tar.gz

    # Extract
    tar -xzf gopen-linux-$(uname -m).tar.gz

    # Move to PATH
    sudo mv gopen /usr/local/bin/

    # Verify installation
    gopen --version
    ```

=== "Windows"

    ```powershell
    # Download from GitHub releases
    # Extract gopen.exe
    # Add to PATH or move to a directory in PATH

    # Verify installation
    gopen --version
    ```

### From Source (Cargo)

If you have Rust and Cargo installed:

```bash
# Install from crates.io (when published)
cargo install gopen

# Or install from git
cargo install --git https://github.com/jrfk/gopen

# Or build from local source
git clone https://github.com/jrfk/gopen
cd gopen
cargo install --path .
```

## Shell Completion

Set up tab completion for faster command entry:

=== "Zsh"

    ```bash
    # Generate completion script
    mkdir -p ~/.zsh/completions
    gopen generate-completion zsh > ~/.zsh/completions/_gopen

    # Load completions (add to ~/.zshrc)
    autoload -U compinit && compinit
    ```

=== "Bash"

    ```bash
    # Generate completion script
    gopen generate-completion bash | sudo tee /etc/bash_completion.d/gopen

    # Or for user-only installation
    mkdir -p ~/.local/share/bash-completion/completions
    gopen generate-completion bash > ~/.local/share/bash-completion/completions/gopen
    ```

=== "Fish"

    ```bash
    # Generate completion script
    mkdir -p ~/.config/fish/completions
    gopen generate-completion fish > ~/.config/fish/completions/gopen.fish
    ```

=== "PowerShell"

    ```powershell
    # Generate completion script
    gopen generate-completion powershell | Out-File -FilePath $PROFILE\..\Completions\gopen.ps1
    ```

After setting up completion, you can:

- Press `Tab` after `gopen` to see available services
- Type partial service names and press `Tab` to autocomplete
- See project ID suggestions (when configured)

To enable project ID completion, run `gopen init` once to cache IDs (requires `gcloud`).

## Verify Installation

Check that `gopen` is properly installed:

```bash
# Check version
gopen --version

# List supported services
gopen --list

# View help
gopen --help
```

## Updating

To update to the latest version:

=== "From Releases"

    Download and install the latest release using the same steps as initial installation.

=== "Cargo"

    ```bash
    cargo install gopen --force
    ```

## Troubleshooting

### Command not found

If `gopen` is not found after installation:

1. Check that the binary is in a directory in your `PATH`
2. Try running with full path: `/usr/local/bin/gopen`
3. Add the directory to your PATH in `~/.bashrc` or `~/.zshrc`:

    ```bash
    export PATH="/usr/local/bin:$PATH"
    ```

### Permission denied

If you get permission errors:

```bash
# Make the binary executable
chmod +x /path/to/gopen

# Or install to user directory
mv gopen ~/.local/bin/
```

### Shell completion not working

1. Ensure you've restarted your shell or sourced your config file
2. Check that the completion file is in the correct directory
3. Verify your shell's completion system is enabled

## Uninstallation

To remove `gopen`:

```bash
# Remove binary
sudo rm /usr/local/bin/gopen

# Remove config (optional)
rm -rf ~/.config/gopen  # Linux
rm -rf ~/Library/Application\ Support/gopen  # macOS

# Remove shell completion
rm ~/.zsh/completions/_gopen  # Zsh
rm /etc/bash_completion.d/gopen  # Bash
rm ~/.config/fish/completions/gopen.fish  # Fish
```

## Next Steps

- [Usage Guide](usage.md) - Learn how to use gopen
- [Configuration](configuration.md) - Set up default project and preferences
