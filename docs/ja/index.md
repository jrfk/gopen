---
icon: lucide/zap
---

# gopen

**Google Cloud Console サービスを高速で開く CLI ツール**

`gopen` は Rust ベースのコマンドラインツールで、ターミナルから Google Cloud Console サービスを素早く開くことができます。Web インターフェースをクリックして回る必要はありません。コマンドを入力するだけで、必要なサービスに直接ジャンプできます。

## 特徴

- **:zap: 高速**: 100ms未満の起動時間
- **:rocket: サービスエイリアス**: `bq` (BigQuery)、`gcs` (Cloud Storage) などの短縮名が使用可能
- **:gear: スマートなプロジェクト検出**: 設定または `gcloud` からプロジェクトIDを自動解決
- **:repeat: 最後のサービス**: 最後にアクセスしたサービスをすぐに再オープン
- **:book: API ドキュメント**: 1つのコマンドでサービスドキュメントを開く
- **:shell: シェル補完**: サービスとプロジェクトIDのタブ補完
- **:package: クロスプラットフォーム**: macOS、Linux、Windows で動作

## クイックスタート

### インストール

=== "Homebrew (macOS/Linux)"

    ```bash
    # 準備中
    brew install gopen
    ```

=== "Cargo"

    ```bash
    cargo install gopen
    ```

=== "リリースから"

    プラットフォームに応じた最新リリースをダウンロード：

    ```bash
    # macOS
    tar -xzf gopen-macos-$(uname -m).tar.gz
    sudo mv gopen /usr/local/bin/

    # Linux
    tar -xzf gopen-linux-$(uname -m).tar.gz
    sudo mv gopen /usr/local/bin/
    ```

### 基本的な使い方

```bash
# 設定/gcloud からプロジェクトを使用して BigQuery を開く
gopen bq

# 特定のプロジェクトで Cloud Storage を開く
gopen gcs my-project-id

# サポートされているサービスを一覧表示
gopen --list

# API ドキュメントを開く
gopen --open-api run

# 最後のサービスを再オープン
gopen last
```

## なぜ gopen を使うのか？

Google Cloud Platform で作業する際、コンソールの異なるサービス間を頻繁に切り替える必要があります。従来の方法では：

1. ブラウザを開く
2. console.cloud.google.com にアクセス
3. 適切なサービスを見つける
4. 正しいプロジェクトを選択

代わりに、こう入力するだけです：

```bash
gopen run my-project
```

これで完了です。:tada:

## 次のステップ

- [インストールガイド](installation.md) - 詳細なインストール手順
- [使い方ガイド](usage.md) - 利用可能なコマンドとオプションを学ぶ
- [設定](configuration.md) - デフォルトプロジェクトと設定をセットアップ
- [サービス](services.md) - サポートされている全GCPサービスを確認
- [開発](development.md) - gopen への貢献

## ライセンス

MIT License - 詳細は [LICENSE](https://github.com/jrfk/gopen/blob/main/LICENSE) を参照してください。
