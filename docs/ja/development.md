---
icon: lucide/code
---

# 開発ガイド

`gopen` のビルド、テスト、貢献方法を学びます。

## 前提条件

- Rust 1.74 以降
- Git
- （オプション）`just` コマンドランナー
- （オプション）テストカバレッジ用の `cargo-tarpaulin`

## ソースの取得

リポジトリをクローン：

```bash
git clone https://github.com/jrfk/gopen.git
cd gopen
```

## ビルド

### 開発ビルド

```bash
cargo build
# バイナリ: target/debug/gopen
```

### リリースビルド

```bash
cargo build --release
# バイナリ: target/release/gopen
```

### just の使用

`just` がインストールされている場合：

```bash
just build      # 開発ビルド
just release    # リリースビルド
just install    # cargo bin にインストール
```

## テストの実行

### 全テスト

```bash
cargo test
```

現在のテストカバレッジ: **91.23%**（102 テスト）

### テストカバレッジ

`cargo-tarpaulin` をインストール：

```bash
cargo install cargo-tarpaulin
```

カバレッジレポートを生成：

```bash
cargo tarpaulin --out Html
# 開く: tarpaulin-report.html
```

### 特定のテストを実行

```bash
# パターンに一致するテストを実行
cargo test parse_service

# 出力付きで実行
cargo test -- --nocapture

# 特定のテストを実行
cargo test test_cli_parse_alias_bq
```

## コード品質

### リント

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

PR 承認には警告ゼロで合格する必要があります。

### フォーマット

```bash
cargo fmt

# フォーマットチェック
cargo fmt -- --check
```

## プロジェクト構造

```
gopen/
├── src/
│   └── main.rs           # 全ソースコード（単一ファイルバイナリ）
├── docs/
│   ├── en/               # 英語ドキュメントソース
│   └── ja/               # 日本語ドキュメントソース
├── site/                 # 生成されたドキュメント（英語）
│   └── ja/               # 生成されたドキュメント（日本語）
├── tests/                # 統合テスト（追加される場合）
├── Cargo.toml           # 依存関係とメタデータ
├── Cargo.lock           # 依存関係のバージョン
├── justfile             # タスクランナー設定
└── README.md            # プロジェクト概要
```

### ソースコードの構成

アプリケーション全体は `src/main.rs` にあります：

- **CLI 定義**（13-35行）：`clap` 引数解析
- **Service Enum**（49-81行）：サービス定義とパス
- **Config**（83-87行）：設定構造
- **メインロジック**（89-188行）：コマンドディスパッチと実行
- **ヘルパー関数**（190-250行）：URL 構築、設定 I/O
- **テスト**（278行以降）：ユニットおよび統合テスト

## 新しいサービスの追加

### ステップ1: Service Enum に追加

```rust
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum Service {
    Bigquery,
    Run,
    // ... 既存のサービス
    Compute,  // ここに追加
}
```

### ステップ2: パスマッピングを追加

```rust
impl Service {
    fn path(&self) -> &'static str {
        match self {
            // ... 既存のマッピング
            Service::Compute => "compute/instances",  // ここに追加
        }
    }
}
```

### ステップ3: API URL を追加

```rust
fn api_url(&self) -> &'static str {
    match self {
        // ... 既存の URL
        Service::Compute => "https://cloud.google.com/compute/docs",  // ここに追加
    }
}
```

### ステップ4: サービスリストに追加

```rust
fn all_services() -> Vec<&'static str> {
    vec![
        "bigquery", "run", "iam", "storage", "logs", "dashboard",
        "compute"  // ここに追加
    ]
}
```

### ステップ5: エイリアスを追加（ある場合）

```rust
fn parse_service_arg(name: &str) -> Result<Service, String> {
    match name.to_lowercase().as_str() {
        // ... 既存のマッピング
        "compute" | "gce" => Ok(Service::Compute),  // ここに追加
        _ => Err(format!("Unknown service...")),
    }
}
```

### ステップ6: テストを追加

```rust
#[test]
fn test_parse_service_name_compute() {
    let result = parse_service_name("compute");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Service::Compute);
}

#[test]
fn test_parse_service_name_alias_gce() {
    let result = parse_service_name("gce");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Service::Compute);
}

#[test]
fn test_service_path_compute() {
    assert_eq!(Service::Compute.path(), "compute/instances");
}
```

### ステップ7: テストを実行

```bash
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt
```

## 開発ワークフロー

### 1. ブランチを作成

```bash
git checkout -b feature/add-compute-engine
```

### 2. 変更を加える

以下のコーディングガイドラインに従ってください。

### 3. ローカルでテスト

```bash
# テストを実行
cargo test

# リントチェック
cargo clippy --all-targets --all-features -- -D warnings

# コードをフォーマット
cargo fmt

# テストカバレッジ
cargo tarpaulin
```

### 4. 試してみる

```bash
cargo run -- compute my-project
cargo run -- --list
cargo run -- --help
```

### 5. 変更をコミット

```bash
git add src/main.rs
git commit -m "feat: add Compute Engine service"
```

[Conventional Commits](https://www.conventionalcommits.org/ja/) に従う：

- `feat:` 新機能
- `fix:` バグ修正
- `docs:` ドキュメント
- `test:` テスト
- `refactor:` コードリファクタリング
- `chore:` メンテナンス

### 6. プッシュして PR を作成

```bash
git push origin feature/add-compute-engine
```

次に GitHub でプルリクエストを作成します。

## コーディングガイドライン

### 一般原則

- **不変性**: 不変パターンを使用し、ミューテーションを避ける
- **エラーハンドリング**: コンテキストと共に `anyhow::Result` を使用
- **パニック禁止**: エラーを適切に処理
- **明確な名前**: 分かりやすい関数名と変数名
- **コメント**: 複雑なロジックは英語でドキュメント化

### コードスタイル

- Rust 2024 のイディオムに従う
- 4スペースインデント（`rustfmt` で処理）
- 関数/変数は snake_case
- 型/列挙型は UpperCamelCase
- 1行最大100文字

### テスト要件

- すべての新機能にテストを追加
- 80%以上のテストカバレッジを維持
- 成功ケースとエラーケースの両方をテスト
- 分かりやすいテスト名を使用

例：

```rust
#[test]
fn test_parse_service_name_with_valid_alias() {
    // テストの説明をここに
    let result = parse_service_name("bq");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Service::Bigquery);
}
```

## 継続的インテグレーション

すべてのプルリクエストは次を合格する必要があります：

1. **ビルド**: `cargo build`
2. **テスト**: `cargo test`
3. **リント**: `cargo clippy --all-targets --all-features -- -D warnings`
4. **フォーマット**: `cargo fmt -- --check`

CI は以下で実行されます：
- Ubuntu latest
- 詳細は `.github/workflows/ci.yml` を確認

## リリースプロセス

リリースは GitHub Actions により自動化されています：

### リリースの作成

1. `Cargo.toml` でバージョンを更新：
   ```toml
   version = "0.2.0"
   ```

2. コミットしてタグ付け：
   ```bash
   git add Cargo.toml
   git commit -m "chore: bump version to 0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

3. GitHub Actions が実行：
   - macOS 用にビルド（x86_64、arm64）
   - Linux 用にビルド（x86_64、aarch64）
   - Windows 用にビルド（x86_64）
   - GitHub リリースを作成
   - バイナリアーティファクトを添付

## ドキュメント

### ドキュメントをローカルでビルド

`zensical` をインストール：

```bash
# uvx を使用（推奨）
uvx zensical serve

# またはグローバルインストール
pip install zensical
zensical serve
```

`http://localhost:8000` を訪問

### ドキュメントの更新

1. `docs/en/` または `docs/ja/` 内のファイルを編集
2. `uvx zensical serve` を実行してプレビュー
3. `uvx zensical build` を実行して `site/` を生成（英語）
4. `uvx zensical build -f zensical.ja.toml` を実行して `site/ja/` を生成（日本語）
5. `docs/` のみコミット（生成された `site/` は無視）

ドキュメントは `main` へのプッシュ時に GitHub Pages に自動デプロイされます。

## デバッグ

### Rust バックトレースを有効化

```bash
RUST_BACKTRACE=1 cargo run -- bq my-project
```

### シンボル付きデバッグビルド

```bash
cargo build
lldb target/debug/gopen
# または
rust-gdb target/debug/gopen
```

### プリントデバッグ

一時的なデバッグ出力を追加：

```rust
eprintln!("DEBUG: project_id = {:?}", project_id);
```

## パフォーマンス

### 起動時間のベンチマーク

```bash
time target/release/gopen --version
```

目標: < 100ms

### プロファイリング

`cargo-flamegraph` を使用：

```bash
cargo install flamegraph
cargo flamegraph -- bq my-project
```

## ヘルプを得る

- **GitHub Issues**: [github.com/jrfk/gopen/issues](https://github.com/jrfk/gopen/issues)
- **Pull Requests**: [github.com/jrfk/gopen/pulls](https://github.com/jrfk/gopen/pulls)
- **Discussions**: [github.com/jrfk/gopen/discussions](https://github.com/jrfk/gopen/discussions)

## ライセンス

`gopen` に貢献することにより、あなたの貢献は MIT License の下でライセンスされることに同意したものとみなされます。

## 次のステップ

- [ソースコード](https://github.com/jrfk/gopen/blob/main/src/main.rs)を読む
- [オープン Issue](https://github.com/jrfk/gopen/issues) を確認
- [プルリクエスト](https://github.com/jrfk/gopen/pulls)をレビュー
- ディスカッションに参加！
