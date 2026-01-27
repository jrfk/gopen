---
icon: lucide/cloud
---

# サポートされているサービス

`gopen` でサポートされているすべての Google Cloud Platform サービスのリスト。

## 現在のサービス

### BigQuery

**データウェアハウスと分析**

- **コマンド**: `gopen bigquery [project]`
- **エイリアス**: `bq`
- **コンソールパス**: `/bigquery`
- **API ドキュメント**: [cloud.google.com/bigquery/docs](https://cloud.google.com/bigquery/docs)

```bash
gopen bq my-project
gopen bigquery my-project
gopen --open-api bq
```

---

### Cloud Run

**サーバーレスコンテナ**

- **コマンド**: `gopen run [project]`
- **エイリアス**: `cloudrun`
- **コンソールパス**: `/run`
- **API ドキュメント**: [cloud.google.com/run/docs](https://cloud.google.com/run/docs)

```bash
gopen run my-project
gopen cloudrun my-project
gopen --open-api run
```

---

### IAM & Admin

**ID とアクセス管理**

- **コマンド**: `gopen iam [project]`
- **エイリアス**: なし
- **コンソールパス**: `/iam-admin`
- **API ドキュメント**: [cloud.google.com/iam/docs](https://cloud.google.com/iam/docs)

```bash
gopen iam my-project
gopen --open-api iam
```

---

### Cloud Storage

**オブジェクトストレージ**

- **コマンド**: `gopen storage [project]`
- **エイリアス**: `gcs`
- **コンソールパス**: `/storage/browser`
- **API ドキュメント**: [cloud.google.com/storage/docs](https://cloud.google.com/storage/docs)

```bash
gopen gcs my-project
gopen storage my-project
gopen --open-api storage
```

---

### Cloud Logging

**ログ管理と分析**

- **コマンド**: `gopen logs [project]`
- **エイリアス**: なし
- **コンソールパス**: `/logs/viewer`
- **API ドキュメント**: [cloud.google.com/logging/docs](https://cloud.google.com/logging/docs)

```bash
gopen logs my-project
gopen --open-api logs
```

---

### Dashboard (Home)

**プロジェクト概要とダッシュボード**

- **コマンド**: `gopen dashboard [project]` または `gopen [project]`
- **エイリアス**: `home`
- **コンソールパス**: `/home/dashboard`
- **API ドキュメント**: なし

```bash
gopen
gopen home my-project
gopen dashboard my-project
```

---

## サービスエイリアス

全エイリアスのクイックリファレンス：

| エイリアス | 正式名称 | サービス |
|-------|-----------|---------|
| `bq` | `bigquery` | BigQuery |
| `cloudrun` | `run` | Cloud Run |
| `gcs` | `storage` | Cloud Storage |
| `home` | `dashboard` | Dashboard |

すべてのサービス名とエイリアスは**大文字小文字を区別しません**：

```bash
gopen bq          # 動作します
gopen BQ          # これも動作します
gopen BigQuery    # これも動作します
```

## URL 形式

すべてのサービスは次の URL パターンで開きます：

```
https://console.cloud.google.com/<service-path>?project=<project-id>
```

例：

- BigQuery: `https://console.cloud.google.com/bigquery?project=my-project`
- Cloud Run: `https://console.cloud.google.com/run?project=my-project`
- Storage: `https://console.cloud.google.com/storage/browser?project=my-project`

## 新しいサービスのリクエスト

さらにサービスを追加したいですか？方法は次のとおりです：

### 利用可能なサービスを確認

サービスを追加できるか確認するには、次を訪問：

```
https://console.cloud.google.com/<service-name>?project=your-project
```

動作する場合、そのサービスは `gopen` に追加できます！

### リクエストを送信

GitHub で Issue を開く：

1. [github.com/jrfk/gopen/issues](https://github.com/jrfk/gopen/issues) にアクセス
2. "New Issue" をクリック
3. このテンプレートを使用：

```markdown
**サービス名**: Compute Engine
**コンソールパス**: /compute/instances
**提案コマンド**: gopen compute
**提案エイリアス**: gce
**API ドキュメント URL**: https://cloud.google.com/compute/docs
```

### 貢献

またはプルリクエストを送信してください！手順については[開発ガイド](development.md)を参照してください。

## 予定されているサービス

将来のリリースで予定されているサービス：

- Compute Engine (`gopen compute`, `gce`)
- Kubernetes Engine (`gopen gke`)
- Cloud Functions (`gopen functions`)
- Cloud SQL (`gopen sql`)
- Pub/Sub (`gopen pubsub`)
- Artifact Registry (`gopen artifacts`)
- Secret Manager (`gopen secrets`)
- Monitoring (`gopen monitoring`)
- Billing (`gopen billing`)

## サービスカバレッジの目標

**現在**: 6 サービス
**目標**: すべての主要 GCP サービスをカバー

ロードマップ：

1. **コアサービス**（compute、storage、networking）- 2024年 Q1
2. **データ＆AI サービス**（BigQuery、AI Platform、Dataflow）- 2024年 Q2
3. **開発者ツール**（Cloud Build、Source Repositories）- 2024年 Q2
4. **管理＆運用**（Monitoring、Logging、Billing）- 2024年 Q3
5. **フルカバレッジ**（すべてのコンソールサービス）- 2024年 Q4

## API ドキュメント

すべてのサービスには次の方法でアクセス可能な API ドキュメントがあります：

```bash
gopen --open-api <service>
```

これにより、公式の Google Cloud ドキュメントがブラウザで開きます。

## 次のステップ

- [使い方ガイド](usage.md) - これらのサービスの使用方法を学ぶ
- [設定](configuration.md) - デフォルトプロジェクトをセットアップ
- [開発](development.md) - 新しいサービスを自分で追加
