---
icon: lucide/download
---

# インストール

`gopen` には複数のインストール方法があります。

## 前提条件

- macOS、Linux、または Windows
- シェル補完用: bash、zsh、fish、powershell、または elvish

## インストール方法

### GitHub リリースから（推奨）

[最新リリース](https://github.com/jrfk/gopen/releases)から事前ビルド済みバイナリをダウンロード：

=== "macOS"

    ```bash
    # アーキテクチャ（arm64 または x86_64）に応じてダウンロード
    curl -LO https://github.com/jrfk/gopen/releases/latest/download/gopen-macos-$(uname -m).tar.gz

    # 展開
    tar -xzf gopen-macos-$(uname -m).tar.gz

    # PATH に移動
    sudo mv gopen /usr/local/bin/

    # インストール確認
    gopen --version
    ```

=== "Linux"

    ```bash
    # アーキテクチャ（x86_64 または aarch64）に応じてダウンロード
    curl -LO https://github.com/jrfk/gopen/releases/latest/download/gopen-linux-$(uname -m).tar.gz

    # 展開
    tar -xzf gopen-linux-$(uname -m).tar.gz

    # PATH に移動
    sudo mv gopen /usr/local/bin/

    # インストール確認
    gopen --version
    ```

=== "Windows"

    ```powershell
    # GitHub リリースからダウンロード
    # gopen.exe を展開
    # PATH に追加するか、PATH 上のディレクトリに移動

    # インストール確認
    gopen --version
    ```

### ソースから（Cargo）

Rust と Cargo がインストールされている場合：

```bash
# crates.io からインストール（公開後）
cargo install gopen

# または git からインストール
cargo install --git https://github.com/jrfk/gopen

# またはローカルソースからビルド
git clone https://github.com/jrfk/gopen
cd gopen
cargo install --path .
```

## シェル補完

より高速なコマンド入力のためタブ補完を設定：

=== "Zsh"

    ```bash
    # 補完スクリプトを生成
    mkdir -p ~/.zsh/completions
    gopen generate-completion zsh > ~/.zsh/completions/_gopen

    # 補完を読み込む（~/.zshrc に追加）
    autoload -U compinit && compinit
    ```

=== "Bash"

    ```bash
    # 補完スクリプトを生成
    gopen generate-completion bash | sudo tee /etc/bash_completion.d/gopen

    # またはユーザー専用インストール
    mkdir -p ~/.local/share/bash-completion/completions
    gopen generate-completion bash > ~/.local/share/bash-completion/completions/gopen
    ```

=== "Fish"

    ```bash
    # 補完スクリプトを生成
    mkdir -p ~/.config/fish/completions
    gopen generate-completion fish > ~/.config/fish/completions/gopen.fish
    ```

=== "PowerShell"

    ```powershell
    # 補完スクリプトを生成
    gopen generate-completion powershell | Out-File -FilePath $PROFILE\..\Completions\gopen.ps1
    ```

補完設定後、以下が可能になります：

- `gopen` の後に `Tab` を押して利用可能なサービスを表示
- 部分的なサービス名を入力して `Tab` を押すと自動補完
- プロジェクトIDの候補を表示（設定時）

プロジェクトID補完を有効にするには、`gcloud` が入っている状態で `gopen init` を1回実行してキャッシュを作成します。

## インストール確認

`gopen` が正しくインストールされているか確認：

```bash
# バージョン確認
gopen --version

# サポートされているサービスを一覧表示
gopen --list

# ヘルプを表示
gopen --help
```

## 更新

最新バージョンへの更新：

=== "リリースから"

    初回インストールと同じ手順で最新リリースをダウンロードしてインストールします。

=== "Cargo"

    ```bash
    cargo install gopen --force
    ```

## トラブルシューティング

### コマンドが見つからない

インストール後に `gopen` が見つからない場合：

1. バイナリが `PATH` 内のディレクトリにあることを確認
2. フルパスで実行してみる: `/usr/local/bin/gopen`
3. `~/.bashrc` または `~/.zshrc` で PATH にディレクトリを追加：

    ```bash
    export PATH="/usr/local/bin:$PATH"
    ```

### 権限拒否

権限エラーが発生する場合：

```bash
# バイナリを実行可能にする
chmod +x /path/to/gopen

# またはユーザーディレクトリにインストール
mv gopen ~/.local/bin/
```

### シェル補完が動作しない

1. シェルを再起動するか、設定ファイルを再読み込み
2. 補完ファイルが正しいディレクトリにあることを確認
3. シェルの補完システムが有効になっているか確認

## アンインストール

`gopen` を削除するには：

```bash
# バイナリを削除
sudo rm /usr/local/bin/gopen

# 設定を削除（オプション）
rm -rf ~/.config/gopen  # Linux
rm -rf ~/Library/Application\ Support/gopen  # macOS

# シェル補完を削除
rm ~/.zsh/completions/_gopen  # Zsh
rm /etc/bash_completion.d/gopen  # Bash
rm ~/.config/fish/completions/gopen.fish  # Fish
```

## 次のステップ

- [使い方ガイド](usage.md) - gopen の使い方を学ぶ
- [設定](configuration.md) - デフォルトプロジェクトと設定をセットアップ
