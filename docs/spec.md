🦀 gopen – Requirements (要件定義)

Google Cloud Console の各サービスを CLI から素早く開くためのツール。
macOS / Linux / Windows のクロスプラットフォーム対応。

⸻

1. 🎯 ゴール
	•	CLI から gopen <service> で Google Cloud Console を開く。
	•	ターミナル操作のスピードを損なわず、日常的に使えるユーティリティを提供する。
	•	Rust 製で高速・安全、追加依存を少なくする（単体バイナリ配布可能）。

⸻

2. 🧩 機能要件

2.1 基本機能

機能	説明
gopen <service>	指定サービスの Google Cloud Console をブラウザで開く
gopen <service> <project_id>	任意のプロジェクト ID を指定可能
デフォルトプロジェクトの自動取得	指定なし → ~/.config/gopen/config.toml → gcloud config 順で解決
クロスプラットフォーム対応	macOS / Linux / Windows で開ける（open::that）


⸻

2.2 サービス一覧

コマンド引数	GCP Console パス
bigquery / bq	bigquery
run / cloudrun	run
iam	iam-admin
storage / gcs	storage/browser
logs	logs/viewer
（省略時）	home/dashboard


⸻

2.3 拡張機能

2.3.1 --list
	•	サポートしているサービス一覧を表示する。

2.3.2 --open-api <service>
	•	指定サービスの API ドキュメントページを開く。
	•	例：gopen --open-api run

2.3.3 設定ファイル ~/.config/gopen/config.toml
	•	デフォルトプロジェクト ID を指定可能
	•	最後に開いたサービスを記録

例：

default_project = "my-gcp-project"
last_service = "Run"

2.3.4 gopen last
	•	最後に開いたサービスを再度開く

2.3.5 -v / --version
	•	現在バージョンを表示（clap の自動生成）

⸻

3. 🛠️ 技術要件

3.1 使用クレート

目的	crate
CLI パーサ	clap
シェル補完	clap_complete（オプション）
エラー処理	anyhow
ブラウザ起動	open
設定ファイル	toml + serde
設定ディレクトリ取得	dirs


⸻

3.2 開発環境
	•	Rust 1.74+（MSRV は現行 stable 前後を想定）
	•	クロスプラットフォームビルドは GitHub Actions で対応可能

⸻

4. 🧪 補完（Shell Completion）要件

gopen --generate-completion <shell>
で補完スクリプトを生成できるようにする。

サポート対象：
	•	bash
	•	zsh
	•	fish
	•	powershell

インストール例（zsh）：

gopen --generate-completion zsh > ~/.zsh/completions/_gopen
autoload -U compinit && compinit


⸻

5. 📁 ディレクトリ構成（標準的 Cargo 構成）

gopen/
├── Cargo.toml
├── src
│   ├── main.rs
│   └── config.rs（必要なら）
├── README.md
└── LICENSE


⸻

6. 🔧 非機能要件

項目	要件
起動速度	100ms 未満
配布	単体バイナリ（Mac / Linux）
信頼性	設定ファイル破損時は安全に fail する
ユーザビリティ	わかりやすいエラー表示（赤字アイコン付き）


⸻

7. 🔮 今後の追加機能アイデア（任意）
	•	https://github.com/zensical/zensical ライブラリのドキュメントを書く計画を追加する
	•	gopen billing のような追加サービス対応
	•	カスタムエイリアス（例：gopen apps → App Engine）
	•	.gopen/services.toml でユーザー定義のサービス追加
	•	GCP Organization / Folder 対応
	•	プロジェクト検索 UI（fzf 方式）

