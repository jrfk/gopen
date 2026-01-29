---
icon: lucide/terminal
---

# 使い方ガイド

`gopen` を使って Google Cloud Console サービスに素早くアクセスする方法を学びます。

## 基本構文

```bash
gopen [オプション] [サービス] [プロジェクトID] [コマンド]
```

## サービスを開く

### デフォルトプロジェクトで開く

```bash
# BigQuery を開く（設定または gcloud からプロジェクトを使用）
gopen bigquery

# Cloud Run を開く
gopen run

# Storage を開く
gopen storage
```

### 特定のプロジェクトで開く

```bash
# 特定のプロジェクトで BigQuery を開く
gopen bigquery my-project-id

# プロジェクトを指定して Cloud Storage を開く
gopen gcs production-project
```

### サービスエイリアスの使用

一般的なサービスには短縮エイリアスが用意されています：

```bash
gopen bq           # BigQuery
gopen gcs          # Cloud Storage
gopen cloudrun     # Cloud Run
gopen home         # Dashboard
```

エイリアスは大文字小文字を区別しません：

```bash
gopen BQ           # 動作します
gopen BigQuery     # これも動作します
gopen CLOUDRUN     # これも動作します
```

## デフォルトサービス

サービスを指定しない場合、ダッシュボードが開きます：

```bash
# ホームダッシュボードを開く
gopen
gopen my-project-id
```

## 利用可能なサービスを一覧表示

サポートされている全サービスを表示：

```bash
gopen --list
```

出力：
```
List of supported services:
- bigquery
- run
- iam
- storage
- logs
- dashboard
```

## API ドキュメントを開く

サービスの公式 Google Cloud ドキュメントを開く：

```bash
# Cloud Run のドキュメントを開く
gopen --open-api run

# BigQuery のドキュメントを開く
gopen --open-api bq
```

## 最後のサービスを再オープン

最後にアクセスしたサービスをすぐに再オープン：

```bash
# サービスを開く
gopen bq my-project

# 後で、それを再オープン
gopen last
```

最後のサービスは設定ファイルに自動的に保存されます。

## プロジェクトID の解決

`gopen` はプロジェクトIDを次の優先順位で解決します：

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

いずれも見つからない場合、エラーが表示されます：

```
Error: Project ID not specified and not found in config or gcloud.
```

## シェル補完

シェル補完をインストールすると、Tab を使って以下ができます：

**サービス名の補完：**
```bash
gopen bi<Tab>     # 'bigquery' に補完
gopen gc<Tab>     # 'gcs' に補完
```

**全サービスを表示：**
```bash
gopen <Tab><Tab>  # 利用可能な全サービスを表示
```

**プロジェクトIDの補完（gcloud が必要）：**
```bash
gopen init
gopen generate-completion zsh > ~/.zsh/completions/_gopen
```

その後、`gopen <service> <Tab>` でキャッシュ済みのプロジェクトIDが候補に出ます。

## コマンドリファレンス

### フラグ

| フラグ | 説明 | 例 |
|------|-------------|---------|
| `--list` | サポートされている全サービスを一覧表示 | `gopen --list` |
| `--open-api <サービス>` | API ドキュメントを開く | `gopen --open-api run` |
| `-h, --help` | ヘルプメッセージを表示 | `gopen --help` |
| `-V, --version` | バージョンを表示 | `gopen --version` |

### サブコマンド

| コマンド | 説明 | 例 |
|---------|-------------|---------|
| `last` | 最後のサービスを再オープン | `gopen last` |
| `init` | 補完用プロジェクトキャッシュを作成 | `gopen init` |
| `generate-completion <シェル>` | シェル補完を生成 | `gopen generate-completion zsh` |

## 使用例

### 素早いサービスアクセス

```bash
# 本番プロジェクトの BigQuery にジャンプ
gopen bq prod-project

# ステージング環境のログを確認
gopen logs staging-project

# IAM 設定を表示
gopen iam my-project
```

### 複数プロジェクトでの作業

```bash
# 開発作業
gopen run dev-project

# 本番環境のステータス確認
gopen run prod-project

# 開発環境に戻る
gopen last
```

### API ドキュメントの検索

```bash
# Cloud Run API リファレンスを確認する必要がある？
gopen --open-api run

# Storage API ドキュメント
gopen --open-api gcs
```

### 他のツールとの組み合わせ

```bash
# 現在の gcloud プロジェクトを取得して開く
gopen bq $(gcloud config get-value project)

# 環境変数からプロジェクトを使用してサービスを開く
gopen run $GCP_PROJECT

# スクリプトでの使用
for project in dev staging prod; do
  echo "Opening BigQuery for $project"
  gopen bq $project
  sleep 2
done
```

## ヒント＆トリック

### デフォルトプロジェクトを設定

毎回プロジェクトIDを入力する代わりに、設定ファイルでデフォルトを設定：

```toml
# ~/.config/gopen/config.toml (Linux)
# ~/Library/Application Support/gopen/config.toml (macOS)
default_project = "my-main-project"
```

これで `gopen bq` は自動的に `my-main-project` を使用します。

### シェルエイリアスを作成

`~/.bashrc` または `~/.zshrc` に追加：

```bash
alias gbq='gopen bq'
alias grun='gopen run'
alias glogs='gopen logs'
```

### tmux/screen での使用

tmux または screen セッション内でも、`gopen` はブラウザを正しく開きます。

## エラーメッセージ

一般的なエラーと解決方法：

| エラー | 解決方法 |
|-------|----------|
| `Unknown service name: 'xyz'` | `gopen --list` で有効なサービスを確認 |
| `Project ID not specified` | プロジェクトIDを追加するか、設定でデフォルトを設定 |
| `Failed to open browser` | ブラウザの設定と権限を確認 |
| `gcloud: command not found` | `gcloud` CLI をインストールするか、プロジェクトを明示的に指定 |

## 次のステップ

- [設定](configuration.md) - デフォルトプロジェクトと設定を構成
- [サービス](services.md) - サポートされているサービスの完全なリスト
- [開発](development.md) - gopen のビルドとカスタマイズ
