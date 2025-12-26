# gopen

Google Cloud Console の各サービスを素早く開くための Rust 製 CLI ツールです。

## インストール
- GitHub リリースのアセットから OS/アーキテクチャに合う `gopen-<os>-<arch>.tar.gz` を取得し、展開してバイナリを PATH 上に配置します。
  - 例（macOS, bash/zsh）:
    ```sh
    tar -xzf gopen-macos-$(uname -m).tar.gz
    sudo mv gopen /usr/local/bin/
    ```
  - 例（Linux, bash）:
    ```sh
    tar -xzf gopen-linux-$(uname -m).tar.gz
    sudo mv gopen /usr/local/bin/
    ```
- Cargo から入れる場合: `cargo install --locked --path .`

## 補完スクリプト
- 補完生成: `gopen generate-completion <shell>`（`bash` / `zsh` / `fish` / `powershell` / `elvish`）
- 設置例:
  - zsh: `gopen generate-completion zsh > ~/.zsh/completions/_gopen && autoload -U compinit && compinit`
  - bash: `gopen generate-completion bash | sudo tee /etc/bash_completion.d/gopen`
  - fish: `gopen generate-completion fish > ~/.config/fish/completions/gopen.fish`

## 使い方
- サービスを開く: `gopen run <project_id>`（省略時は設定/`gcloud`設定を自動解決）
- 一覧表示: `gopen --list`
- API ドキュメントを開く: `gopen --open-api run`
- 前回のサービスを再オープン: `gopen last`

## リリース運用
- タグ命名規則: `v<MAJOR>.<MINOR>.<PATCH>`（例: `v0.1.0`）。main ブランチでタグを作成し、`git tag v0.1.0 && git push origin v0.1.0` としてリリースを開始します。
- GitHub Actions がタグに反応して各 OS のリリースビルドを生成し、リリースにアセットとして添付します。

## 開発メモ
- ビルド: `just build`（または `cargo build`）
- リリースビルド: `just release`（または `cargo build --release`）
- インストール: `just install`
- Lint: `cargo clippy --all-targets --all-features -- -D warnings`
- フォーマット: `cargo fmt`
