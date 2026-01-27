---
icon: lucide/settings
---

# 設定

ワークフローに合わせて `gopen` を設定します。

## 設定ファイルの場所

設定ファイルは以下の場所に自動的に作成されます：

- **Linux**: `~/.config/gopen/config.toml`
- **macOS**: `~/Library/Application Support/gopen/config.toml`
- **Windows**: `%APPDATA%\gopen\config.toml`

## 設定ファイルの形式

設定ファイルは TOML 形式を使用します：

```toml
default_project = "my-gcp-project"
last_service = "Bigquery"
```

## 設定オプション

### デフォルトプロジェクト

毎回入力を避けるため、デフォルトプロジェクトを設定：

```toml
default_project = "production-project"
```

この設定により：

```bash
gopen bq              # 'production-project' を使用
gopen run             # 'production-project' を使用
gopen gcs dev-proj    # 'dev-proj' で上書き
```

### 最後のサービス

最後に開いたサービスは自動的に保存されます：

```toml
last_service = "Storage"
```

これにより `gopen last` コマンドで前回のサービスを再オープンできます。

!!! note
    このフィールドは `gopen` によって自動的に管理されます。手動で編集する必要はありません。

## 設定ファイルの作成

設定ファイルは `gopen` を初めて実行したときに自動的に作成されます。

手動で作成する場合：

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

## プロジェクト解決順序

プロジェクトIDを指定せずに `gopen` を実行すると、次の順序で検索します：

1. **コマンドライン引数**（最優先）
   ```bash
   gopen bq explicit-project
   ```

2. **設定ファイル**（`default_project`）
   ```toml
   default_project = "config-project"
   ```

3. **gcloud CLI**（最低優先）
   ```bash
   gcloud config get-value project
   ```

いずれも見つからない場合、エラーが表示されます。

## 複数プロジェクトのワークフロー

### オプション1: デフォルトプロジェクトを上書き

最もよく使うプロジェクトをデフォルトに設定：

```toml
default_project = "production-project"
```

他のプロジェクトには上書きを使用：

```bash
gopen bq                    # production-project
gopen run dev-project       # dev-project
gopen storage staging-proj  # staging-proj
```

### オプション2: gcloud config を使用

`gcloud` を使ってプロジェクトを切り替え：

```bash
gcloud config set project dev-project
gopen bq  # dev-project を使用

gcloud config set project prod-project
gopen bq  # prod-project を使用
```

### オプション3: シェル環境変数

シェルセッションでプロジェクトを設定：

```bash
export GCP_PROJECT=dev-project
gopen bq $GCP_PROJECT
```

### オプション4: シェルエイリアス

異なるプロジェクト用のエイリアスを作成：

```bash
# ~/.bashrc または ~/.zshrc 内
alias gopen-dev='gopen bq dev-project'
alias gopen-staging='gopen bq staging-project'
alias gopen-prod='gopen bq production-project'
```

## 高度な設定

### ディレクトリごとの設定（将来の機能）

*準備中: プロジェクトディレクトリ内の `.gopen.toml` のサポート*

### 環境変数による上書き（将来の機能）

*準備中: `GOPEN_PROJECT` 環境変数*

## 現在の設定を表示

現在の設定を表示：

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

## 設定のリセット

デフォルトにリセットするには、設定ファイルを削除：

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

次回 `gopen` 使用時にファイルが自動的に再作成されます。

## トラブルシューティング

### 設定ファイルが読み込まれない

1. OS に応じたファイルの場所が正しいか確認
2. TOML 構文が有効か確認
3. ファイルのパーミッションを確認（読み取り可能である必要があります）

### 誤ったプロジェクトが使用される

デバッグのため、これらのコマンドを実行：

```bash
# 設定ファイルを確認
cat ~/.config/gopen/config.toml  # Linux
cat ~/Library/Application\ Support/gopen/config.toml  # macOS

# gcloud デフォルトを確認
gcloud config get-value project

# 常にプロジェクトを明示的に指定
gopen bq my-project-id
```

### 設定ファイルを書き込めない

ディレクトリが存在し、書き込み可能であることを確認：

```bash
# Linux
mkdir -p ~/.config/gopen
chmod 755 ~/.config/gopen

# macOS
mkdir -p ~/Library/Application\ Support/gopen
chmod 755 ~/Library/Application\ Support/gopen
```

## 設定例

### シンプルな単一プロジェクト設定

```toml
default_project = "my-only-project"
```

### マルチ環境設定

異なるプロジェクトでシェルエイリアスを使用：

```bash
# ~/.bashrc または ~/.zshrc
alias gopen-dev='gopen'
alias gopen-staging='f(){ gopen "$1" staging-project; }; f'
alias gopen-prod='f(){ gopen "$1" production-project; }; f'
```

次に使用：

```bash
gopen-dev bq        # 設定からデフォルトを使用
gopen-staging bq    # staging-project を強制
gopen-prod bq       # production-project を強制
```

## 次のステップ

- [サービス](services.md) - サポートされている全 GCP サービスを確認
- [使い方ガイド](usage.md) - 全コマンドとオプションを学ぶ
- [開発](development.md) - gopen をカスタマイズして拡張
