use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{generate, Shell};
use dirs::config_dir;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io,
    path::PathBuf,
    process::Command,
};

/// Google Cloud Consoleを開くCLIツール
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// サービスを直接指定して開く (例: gopen run)
    #[arg(value_enum)]
    service: Option<Service>,

    /// プロジェクトID (省略時は設定ファイル or gcloud config)
    project_id: Option<String>,

    /// サポートサービス一覧を表示
    #[arg(long)]
    list: bool,

    /// APIドキュメントを開く
    #[arg(long, value_enum)]
    open_api: Option<Service>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 最後に開いたサービスを再度開く
    Last,

    /// シェル補完スクリプトを生成
    GenerateCompletion {
        /// 対象シェル (bash, zsh, fish, powershell, elvish)
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum Service {
    Bigquery,
    Run,
    Iam,
    Storage,
    Logs,
    Dashboard,
}

impl Service {
    fn path(&self) -> &'static str {
        match self {
            Service::Bigquery => "bigquery",
            Service::Run => "run",
            Service::Iam => "iam-admin",
            Service::Storage => "storage/browser",
            Service::Logs => "logs/viewer",
            Service::Dashboard => "home/dashboard",
        }
    }

    fn api_url(&self) -> &'static str {
        match self {
            Service::Bigquery => "https://cloud.google.com/bigquery/docs",
            Service::Run => "https://cloud.google.com/run/docs",
            Service::Iam => "https://cloud.google.com/iam/docs",
            Service::Storage => "https://cloud.google.com/storage/docs",
            Service::Logs => "https://cloud.google.com/logging/docs",
            Service::Dashboard => "https://console.cloud.google.com/home/dashboard",
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Config {
    default_project: Option<String>,
    last_service: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 設定ファイルのロード
    let config_path = config_path()?;
    let config: Config = load_config(&config_path)?;

    // --list
    if cli.list {
        println!("🗂️ サポートされているサービス:");
        for s in all_services() {
            println!("- {}", s);
        }
        return Ok(());
    }

    // --open-api
    if let Some(service) = cli.open_api {
        let url = service.api_url();
        println!("📘 Opening API docs: {}", url);
        open::that(url)?;
        return Ok(());
    }

    // サブコマンド
    if let Some(command) = cli.command {
        match command {
            Commands::Last => {
                if let Some(last) = &config.last_service {
                    println!("🔁 再オープン: {}", last);
                    let service = parse_service_name(last)?;
                    return open_service(service, &config, None, &config_path);
                } else {
                    anyhow::bail!("前回開いたサービスが記録されていません。");
                }
            }
            Commands::GenerateCompletion { shell } => {
                let mut cmd = Cli::command();
                generate(shell, &mut cmd, "gopen", &mut io::stdout());
                return Ok(());
            }
        }
    }

    // 通常モード
    let service = cli.service.unwrap_or(Service::Dashboard);
    open_service(service, &config, cli.project_id, &config_path)
}

fn open_service(service: Service, config: &Config, project_arg: Option<String>, config_path: &PathBuf) -> Result<()> {
    let project_id = project_arg
        .or_else(|| config.default_project.clone())
        .or_else(|| get_gcloud_project().ok())
        .context("🚫 プロジェクトIDが未指定、設定にも存在しません。")?;

    let url = format!("https://console.cloud.google.com/{}?project={}", service.path(), project_id);
    println!("🧭 Opening Google Cloud Console...");
    println!("   → Service: {}", service.path());
    println!("   → Project: {}", project_id);

    // 最後に開いたサービスを保存
    save_last_service(service, config_path)?;

    open::that(&url).context("ブラウザを開けませんでした")?;
    Ok(())
}

fn config_path() -> Result<PathBuf> {
    let mut path = config_dir().context("設定ディレクトリが見つかりません")?;
    path.push("gopen");
    fs::create_dir_all(&path)?;
    path.push("config.toml");
    Ok(path)
}

fn load_config(path: &PathBuf) -> Result<Config> {
    if path.exists() {
        let data = fs::read_to_string(path)?;
        Ok(toml::from_str(&data)?)
    } else {
        Ok(Config::default())
    }
}

fn save_last_service(service: Service, path: &PathBuf) -> Result<()> {
    let mut config = load_config(path)?;
    config.last_service = Some(format!("{:?}", service));
    let data = toml::to_string(&config)?;
    fs::write(path, data)?;
    Ok(())
}

fn get_gcloud_project() -> Result<String> {
    let output = Command::new("gcloud")
        .args(["config", "get-value", "project"])
        .output()?;
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if value.is_empty() {
        anyhow::bail!("gcloud config に project が設定されていません。");
    }
    Ok(value)
}

fn all_services() -> Vec<&'static str> {
    vec!["bigquery", "run", "iam", "storage", "logs", "dashboard"]
}

fn parse_service_name(name: &str) -> Result<Service> {
    match name.to_lowercase().as_str() {
        "bigquery" | "bq" => Ok(Service::Bigquery),
        "run" | "cloudrun" => Ok(Service::Run),
        "iam" => Ok(Service::Iam),
        "storage" | "gcs" => Ok(Service::Storage),
        "logs" => Ok(Service::Logs),
        "dashboard" | "home" => Ok(Service::Dashboard),
        _ => anyhow::bail!("不明なサービス名: {}", name),
    }
}
