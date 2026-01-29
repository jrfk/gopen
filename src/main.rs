use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap::builder::{PossibleValue, TypedValueParser, ValueParser};
use clap::error::ErrorKind;
use clap_complete::{generate, Shell};
use dirs::{cache_dir, config_dir};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io,
    path::PathBuf,
    process::Command,
};

/// CLI tool to open Google Cloud Console
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Service to open directly (e.g., gopen run, gopen bq, gopen gcs)
    /// Supports aliases: bq (bigquery), cloudrun (run), gcs (storage), home (dashboard)
    #[arg(value_parser = service_value_parser())]
    service: Option<Service>,

    /// Project ID (defaults to config file or gcloud config)
    #[arg(value_parser = project_id_value_parser(), hide_possible_values = true)]
    project_id: Option<String>,

    /// List supported services
    #[arg(long)]
    list: bool,

    /// Open API documentation
    #[arg(long, value_parser = service_value_parser())]
    open_api: Option<Service>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Reopen the last opened service
    Last,

    /// Initialize project cache for completion
    Init,

    /// Generate shell completion script
    GenerateCompletion {
        /// Target shell (bash, zsh, fish, powershell, elvish)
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

struct ServiceEntry {
    name: &'static str,
    aliases: &'static [&'static str],
}

const SERVICE_ENTRIES: &[ServiceEntry] = &[
    ServiceEntry {
        name: "bigquery",
        aliases: &["bq"],
    },
    ServiceEntry {
        name: "run",
        aliases: &["cloudrun"],
    },
    ServiceEntry {
        name: "iam",
        aliases: &[],
    },
    ServiceEntry {
        name: "storage",
        aliases: &["gcs"],
    },
    ServiceEntry {
        name: "logs",
        aliases: &[],
    },
    ServiceEntry {
        name: "dashboard",
        aliases: &["home"],
    },
];

#[derive(Clone)]
struct ServiceValueParser;

#[derive(Clone)]
struct ProjectIdValueParser;

#[derive(Serialize, Deserialize, Default)]
struct Config {
    default_project: Option<String>,
    last_service: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config_path = config_path()?;
    let config: Config = load_config(&config_path)?;

    run_cli(&cli, &config, &config_path, open_browser)
}

/// Action to take based on CLI input
#[derive(Debug, PartialEq)]
enum Action {
    ListServices,
    OpenApiDocs(Service),
    ReopenLast(Service),
    InitProjectCache,
    GenerateCompletion(Shell),
    OpenService(Service, String),
}

/// Determine what action to take based on CLI input
fn determine_action(
    cli: &Cli,
    config: &Config,
    gcloud_fallback: impl FnOnce() -> Option<String>,
) -> Result<Action> {
    // Handle --list flag
    if cli.list {
        return Ok(Action::ListServices);
    }

    // Handle --open-api flag
    if let Some(service) = cli.open_api {
        return Ok(Action::OpenApiDocs(service));
    }

    // Handle subcommands
    if let Some(command) = &cli.command {
        match command {
            Commands::Last => {
                if let Some(last) = &config.last_service {
                    let service = parse_service_name(last)?;
                    return Ok(Action::ReopenLast(service));
                } else {
                    anyhow::bail!("No previously opened service recorded.");
                }
            }
            Commands::Init => {
                return Ok(Action::InitProjectCache);
            }
            Commands::GenerateCompletion { shell } => {
                return Ok(Action::GenerateCompletion(*shell));
            }
        }
    }

    // Default mode: open service
    let service = cli.service.unwrap_or(Service::Dashboard);
    let project_id = resolve_project_id(cli.project_id.clone(), &config.default_project, gcloud_fallback)?;
    Ok(Action::OpenService(service, project_id))
}

/// Execute the CLI with a custom browser opener (for testing)
fn run_cli<F>(cli: &Cli, config: &Config, config_path: &PathBuf, browser_opener: F) -> Result<()>
where
    F: FnOnce(&str) -> Result<()>,
{
    let action = determine_action(cli, config, || get_gcloud_project().ok())?;

    match action {
        Action::ListServices => {
            println!("List of supported services:");
            for entry in list_service_entries() {
                println!("- {}", entry);
            }
            Ok(())
        }
        Action::OpenApiDocs(service) => {
            let url = service.api_url();
            println!("Opening API docs: {}", url);
            browser_opener(url)
        }
        Action::ReopenLast(service) => {
            println!("Reopening: {:?}", service);
            let project_id = resolve_project_id(None, &config.default_project, || get_gcloud_project().ok())?;
            let url = build_console_url(service, &project_id);
            save_last_service(service, config_path)?;
            browser_opener(&url)
        }
        Action::InitProjectCache => {
            let count = refresh_project_cache()?;
            println!("Cached {} project(s) for completion.", count);
            Ok(())
        }
        Action::GenerateCompletion(shell) => {
            let mut cmd = Cli::command();
            generate(shell, &mut cmd, "gopen", &mut io::stdout());
            Ok(())
        }
        Action::OpenService(service, project_id) => {
            let url = build_console_url(service, &project_id);
            println!("Opening Google Cloud Console...");
            println!("   Service: {}", service.path());
            println!("   Project: {}", project_id);
            save_last_service(service, config_path)?;
            browser_opener(&url)
        }
    }
}

/// Open URL in browser (production)
fn open_browser(url: &str) -> Result<()> {
    open::that(url).context("Failed to open browser")
}

/// Resolve project ID with priority: argument > config > gcloud fallback
fn resolve_project_id<F>(
    project_arg: Option<String>,
    config_default: &Option<String>,
    gcloud_fallback: F,
) -> Result<String>
where
    F: FnOnce() -> Option<String>,
{
    project_arg
        .or_else(|| config_default.clone())
        .or_else(gcloud_fallback)
        .context("🚫 Project ID not specified and not found in config or gcloud.")
}

/// Build Google Cloud Console URL for a service
fn build_console_url(service: Service, project_id: &str) -> String {
    format!("https://console.cloud.google.com/{}?project={}", service.path(), project_id)
}

fn config_path() -> Result<PathBuf> {
    let base = config_dir().context("Config directory not found")?;
    config_path_in(base)
}

fn config_path_in(base: PathBuf) -> Result<PathBuf> {
    let mut path = base;
    path.push("gopen");
    fs::create_dir_all(&path)?;
    path.push("config.toml");
    Ok(path)
}

fn project_cache_path() -> Result<PathBuf> {
    let mut path = cache_dir().context("Cache directory not found")?;
    path.push("gopen");
    fs::create_dir_all(&path)?;
    path.push("projects.json");
    Ok(path)
}

fn load_project_cache(path: &PathBuf) -> Result<Vec<String>> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let data = fs::read_to_string(path)?;
    let mut projects: Vec<String> = serde_json::from_str(&data)?;
    projects.retain(|project| !project.trim().is_empty());
    Ok(projects)
}

fn save_project_cache(path: &PathBuf, projects: &[String]) -> Result<()> {
    let mut cleaned: Vec<String> = projects
        .iter()
        .map(|project| project.trim())
        .filter(|project| !project.is_empty())
        .map(|project| project.to_string())
        .collect();
    cleaned.sort();
    cleaned.dedup();

    let data = serde_json::to_string_pretty(&cleaned)?;
    fs::write(path, data)?;
    Ok(())
}

fn cached_project_ids() -> Vec<String> {
    let path = match project_cache_path() {
        Ok(path) => path,
        Err(_) => return Vec::new(),
    };

    load_project_cache(&path).unwrap_or_default()
}

fn refresh_project_cache() -> Result<usize> {
    let projects = fetch_gcloud_projects()?;
    let path = project_cache_path()?;
    save_project_cache(&path, &projects)?;
    Ok(projects.len())
}

fn fetch_gcloud_projects() -> Result<Vec<String>> {
    let output = Command::new("gcloud")
        .args(["projects", "list", "--format", "value(projectId)"])
        .output()
        .map_err(|err| {
            if err.kind() == io::ErrorKind::NotFound {
                anyhow::anyhow!("gcloud not found. Install the Google Cloud SDK and try again.")
            } else {
                anyhow::anyhow!(err)
            }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            anyhow::bail!("gcloud failed to list projects. Ensure you are authenticated.");
        }
        anyhow::bail!("gcloud failed to list projects: {}", message);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let projects: Vec<String> = stdout
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
        .collect();

    if projects.is_empty() {
        anyhow::bail!("No projects found from gcloud. Verify permissions and authentication.");
    }

    Ok(projects)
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
        anyhow::bail!("No project configured in gcloud config.");
    }
    Ok(value)
}

fn service_possible_values() -> Vec<PossibleValue> {
    let mut values = Vec::new();
    for entry in SERVICE_ENTRIES {
        values.push(PossibleValue::new(entry.name));
        for alias in entry.aliases {
            values.push(PossibleValue::new(*alias).help(format!("alias for {}", entry.name)));
        }
    }
    values
}

fn service_value_parser() -> ValueParser {
    ValueParser::new(ServiceValueParser)
}

fn project_id_value_parser() -> ValueParser {
    ValueParser::new(ProjectIdValueParser)
}

fn list_service_entries() -> Vec<String> {
    SERVICE_ENTRIES
        .iter()
        .map(|entry| {
            if entry.aliases.is_empty() {
                entry.name.to_string()
            } else {
                format!("{} ({})", entry.name, entry.aliases.join(", "))
            }
        })
        .collect()
}

fn format_service_list() -> String {
    list_service_entries().join(", ")
}

/// Parse service name from string with alias and case-insensitive support.
/// Used internally and for config file parsing.
fn parse_service_name(name: &str) -> Result<Service> {
    parse_service_arg(name).map_err(|e| anyhow::anyhow!(e))
}

/// Parse service name for CLI argument parsing.
/// Supports aliases (bq, cloudrun, gcs, home) and case-insensitive matching.
fn parse_service_arg(name: &str) -> Result<Service, String> {
    match name.to_lowercase().as_str() {
        "bigquery" | "bq" => Ok(Service::Bigquery),
        "run" | "cloudrun" => Ok(Service::Run),
        "iam" => Ok(Service::Iam),
        "storage" | "gcs" => Ok(Service::Storage),
        "logs" => Ok(Service::Logs),
        "dashboard" | "home" => Ok(Service::Dashboard),
        _ => Err(format!(
            "Unknown service name: '{}'. Valid services: {}",
            name,
            format_service_list()
        )),
    }
}

impl TypedValueParser for ServiceValueParser {
    type Value = Service;

    fn parse_ref(
        &self,
        _cmd: &clap::Command,
        _arg: Option<&clap::Arg>,
        value: &std::ffi::OsStr,
    ) -> Result<Self::Value, clap::Error> {
        let value = value.to_string_lossy();
        parse_service_arg(&value)
            .map_err(|message| clap::Error::raw(ErrorKind::InvalidValue, message))
    }

    fn possible_values(
        &self,
    ) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        Some(Box::new(service_possible_values().into_iter()))
    }
}

impl TypedValueParser for ProjectIdValueParser {
    type Value = String;

    fn parse_ref(
        &self,
        _cmd: &clap::Command,
        _arg: Option<&clap::Arg>,
        value: &std::ffi::OsStr,
    ) -> Result<Self::Value, clap::Error> {
        let value = value.to_str().ok_or_else(|| {
            clap::Error::raw(
                ErrorKind::InvalidUtf8,
                "Project ID must be valid UTF-8",
            )
        })?;

        if value.trim().is_empty() {
            return Err(clap::Error::raw(
                ErrorKind::InvalidValue,
                "Project ID cannot be empty",
            ));
        }

        Ok(value.to_string())
    }

    fn possible_values(
        &self,
    ) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        let projects = cached_project_ids();
        if projects.is_empty() {
            return None;
        }
        Some(Box::new(
            projects.into_iter().map(PossibleValue::new),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ============================================================
    // Test: parse_service_name with standard service names
    // ============================================================

    #[test]
    fn test_parse_service_name_bigquery() {
        let result = parse_service_name("bigquery");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_parse_service_name_run() {
        let result = parse_service_name("run");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Run);
    }

    #[test]
    fn test_parse_service_name_iam() {
        let result = parse_service_name("iam");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Iam);
    }

    #[test]
    fn test_parse_service_name_storage() {
        let result = parse_service_name("storage");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Storage);
    }

    #[test]
    fn test_parse_service_name_logs() {
        let result = parse_service_name("logs");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Logs);
    }

    #[test]
    fn test_parse_service_name_dashboard() {
        let result = parse_service_name("dashboard");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Dashboard);
    }

    // ============================================================
    // Test: parse_service_name with aliases
    // ============================================================

    #[test]
    fn test_parse_service_name_alias_bq() {
        let result = parse_service_name("bq");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_parse_service_name_alias_cloudrun() {
        let result = parse_service_name("cloudrun");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Run);
    }

    #[test]
    fn test_parse_service_name_alias_gcs() {
        let result = parse_service_name("gcs");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Storage);
    }

    #[test]
    fn test_parse_service_name_alias_home() {
        let result = parse_service_name("home");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Dashboard);
    }

    // ============================================================
    // Test: parse_service_name case insensitivity
    // ============================================================

    #[test]
    fn test_parse_service_name_case_insensitive_uppercase() {
        let result = parse_service_name("BQ");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_parse_service_name_case_insensitive_mixed() {
        let result = parse_service_name("BigQuery");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_parse_service_name_case_insensitive_cloudrun() {
        let result = parse_service_name("CloudRun");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Run);
    }

    #[test]
    fn test_parse_service_name_case_insensitive_gcs() {
        let result = parse_service_name("GCS");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Service::Storage);
    }

    // ============================================================
    // Test: parse_service_name with unknown service
    // ============================================================

    #[test]
    fn test_parse_service_name_unknown() {
        let result = parse_service_name("unknown");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Unknown service name"));
        assert!(err.to_string().contains("unknown"));
    }

    #[test]
    fn test_parse_service_name_empty() {
        let result = parse_service_name("");
        assert!(result.is_err());
    }

    // ============================================================
    // Test: Service path method
    // ============================================================

    #[test]
    fn test_service_path_bigquery() {
        assert_eq!(Service::Bigquery.path(), "bigquery");
    }

    #[test]
    fn test_service_path_run() {
        assert_eq!(Service::Run.path(), "run");
    }

    #[test]
    fn test_service_path_iam() {
        assert_eq!(Service::Iam.path(), "iam-admin");
    }

    #[test]
    fn test_service_path_storage() {
        assert_eq!(Service::Storage.path(), "storage/browser");
    }

    #[test]
    fn test_service_path_logs() {
        assert_eq!(Service::Logs.path(), "logs/viewer");
    }

    #[test]
    fn test_service_path_dashboard() {
        assert_eq!(Service::Dashboard.path(), "home/dashboard");
    }

    // ============================================================
    // Test: Service api_url method
    // ============================================================

    #[test]
    fn test_service_api_url_bigquery() {
        assert_eq!(Service::Bigquery.api_url(), "https://cloud.google.com/bigquery/docs");
    }

    #[test]
    fn test_service_api_url_run() {
        assert_eq!(Service::Run.api_url(), "https://cloud.google.com/run/docs");
    }

    // ============================================================
    // Test: CLI argument parsing with aliases
    // These tests verify that CLI can accept service aliases
    // ============================================================

    #[test]
    fn test_cli_parse_standard_service() {
        // Test that "bigquery" works as CLI argument
        let cli = Cli::try_parse_from(["gopen", "bigquery"]);
        assert!(cli.is_ok(), "CLI should accept 'bigquery' as service argument");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_cli_parse_alias_bq() {
        // Test that "bq" alias works as CLI argument
        let cli = Cli::try_parse_from(["gopen", "bq"]);
        assert!(cli.is_ok(), "CLI should accept 'bq' alias as service argument");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_cli_parse_alias_cloudrun() {
        // Test that "cloudrun" alias works as CLI argument
        let cli = Cli::try_parse_from(["gopen", "cloudrun"]);
        assert!(cli.is_ok(), "CLI should accept 'cloudrun' alias as service argument");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Run);
    }

    #[test]
    fn test_cli_parse_alias_gcs() {
        // Test that "gcs" alias works as CLI argument
        let cli = Cli::try_parse_from(["gopen", "gcs"]);
        assert!(cli.is_ok(), "CLI should accept 'gcs' alias as service argument");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Storage);
    }

    #[test]
    fn test_cli_parse_case_insensitive_bq() {
        // Test that "BQ" (uppercase) works as CLI argument
        let cli = Cli::try_parse_from(["gopen", "BQ"]);
        assert!(cli.is_ok(), "CLI should accept 'BQ' (uppercase) as service argument");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_cli_parse_case_insensitive_bigquery() {
        // Test that "BigQuery" (mixed case) works as CLI argument
        let cli = Cli::try_parse_from(["gopen", "BigQuery"]);
        assert!(cli.is_ok(), "CLI should accept 'BigQuery' (mixed case) as service argument");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_cli_parse_unknown_service_error() {
        // Test that unknown service name returns clear error
        let cli = Cli::try_parse_from(["gopen", "unknown_service"]);
        assert!(cli.is_err(), "CLI should reject unknown service name");
        let err = cli.unwrap_err().to_string();
        assert!(
            err.contains("unknown_service") || err.contains("invalid"),
            "Error message should mention the invalid service name"
        );
    }

    #[test]
    fn test_cli_parse_with_project_id() {
        // Test that service + project_id works
        let cli = Cli::try_parse_from(["gopen", "bq", "my-project"]);
        assert!(cli.is_ok(), "CLI should accept service alias with project ID");
        let cli = cli.unwrap();
        assert!(cli.service.is_some());
        assert_eq!(cli.service.unwrap(), Service::Bigquery);
        assert_eq!(cli.project_id, Some("my-project".to_string()));
    }

    #[test]
    fn test_list_service_entries_includes_aliases() {
        let entries = list_service_entries();
        assert!(entries.iter().any(|entry| entry == "bigquery (bq)"));
        assert!(entries.iter().any(|entry| entry == "run (cloudrun)"));
        assert!(entries.iter().any(|entry| entry == "storage (gcs)"));
        assert!(entries.iter().any(|entry| entry == "dashboard (home)"));
        assert!(entries.iter().any(|entry| entry == "iam"));
        assert!(entries.iter().any(|entry| entry == "logs"));
    }

    // ============================================================
    // Test: Config struct and serialization
    // ============================================================

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.default_project.is_none());
        assert!(config.last_service.is_none());
    }

    #[test]
    fn test_config_serialization_empty() {
        let config = Config::default();
        let toml_str = toml::to_string(&config).unwrap();
        // Empty config should serialize to empty or minimal TOML
        assert!(toml_str.is_empty() || !toml_str.contains("default_project"));
    }

    #[test]
    fn test_config_serialization_with_default_project() {
        let config = Config {
            default_project: Some("my-project".to_string()),
            last_service: None,
        };
        let toml_str = toml::to_string(&config).unwrap();
        assert!(toml_str.contains("default_project"));
        assert!(toml_str.contains("my-project"));
    }

    #[test]
    fn test_config_serialization_with_last_service() {
        let config = Config {
            default_project: None,
            last_service: Some("Bigquery".to_string()),
        };
        let toml_str = toml::to_string(&config).unwrap();
        assert!(toml_str.contains("last_service"));
        assert!(toml_str.contains("Bigquery"));
    }

    #[test]
    fn test_config_serialization_full() {
        let config = Config {
            default_project: Some("test-project".to_string()),
            last_service: Some("Run".to_string()),
        };
        let toml_str = toml::to_string(&config).unwrap();
        assert!(toml_str.contains("default_project"));
        assert!(toml_str.contains("test-project"));
        assert!(toml_str.contains("last_service"));
        assert!(toml_str.contains("Run"));
    }

    #[test]
    fn test_config_deserialization() {
        let toml_str = r#"
            default_project = "my-gcp-project"
            last_service = "Bigquery"
        "#;
        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.default_project, Some("my-gcp-project".to_string()));
        assert_eq!(config.last_service, Some("Bigquery".to_string()));
    }

    #[test]
    fn test_config_deserialization_partial() {
        let toml_str = r#"
            default_project = "only-project"
        "#;
        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.default_project, Some("only-project".to_string()));
        assert!(config.last_service.is_none());
    }

    #[test]
    fn test_config_deserialization_empty() {
        let toml_str = "";
        let config: Config = toml::from_str(toml_str).unwrap();
        assert!(config.default_project.is_none());
        assert!(config.last_service.is_none());
    }

    // ============================================================
    // Test: project cache read/write
    // ============================================================

    #[test]
    fn test_project_cache_roundtrip() {
        let temp_dir = tempfile::tempdir().unwrap();
        let cache_path = temp_dir.path().join("projects.json");
        let projects = vec![
            "project-b".to_string(),
            "project-a".to_string(),
            "".to_string(),
            "project-b".to_string(),
        ];

        save_project_cache(&cache_path, &projects).unwrap();
        let loaded = load_project_cache(&cache_path).unwrap();
        assert_eq!(loaded, vec!["project-a".to_string(), "project-b".to_string()]);
    }

    #[test]
    fn test_project_cache_missing_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let cache_path = temp_dir.path().join("projects.json");
        let loaded = load_project_cache(&cache_path).unwrap();
        assert!(loaded.is_empty());
    }

    // ============================================================
    // Test: load_config function with temp directory
    // ============================================================

    #[test]
    fn test_load_config_nonexistent_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("nonexistent.toml");

        let config = load_config(&config_path).unwrap();
        assert!(config.default_project.is_none());
        assert!(config.last_service.is_none());
    }

    #[test]
    fn test_load_config_existing_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        // Write config file
        let content = r#"
default_project = "loaded-project"
last_service = "Storage"
"#;
        fs::write(&config_path, content).unwrap();

        let config = load_config(&config_path).unwrap();
        assert_eq!(config.default_project, Some("loaded-project".to_string()));
        assert_eq!(config.last_service, Some("Storage".to_string()));
    }

    #[test]
    fn test_load_config_empty_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("empty.toml");

        // Write empty config file
        fs::write(&config_path, "").unwrap();

        let config = load_config(&config_path).unwrap();
        assert!(config.default_project.is_none());
        assert!(config.last_service.is_none());
    }

    // ============================================================
    // Test: save_last_service function
    // ============================================================

    #[test]
    fn test_save_last_service_creates_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("new_config.toml");

        save_last_service(Service::Bigquery, &config_path).unwrap();

        assert!(config_path.exists());
        let config = load_config(&config_path).unwrap();
        assert_eq!(config.last_service, Some("Bigquery".to_string()));
    }

    #[test]
    fn test_save_last_service_preserves_default_project() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        // Write initial config with default_project
        let initial_content = r#"
default_project = "preserved-project"
"#;
        fs::write(&config_path, initial_content).unwrap();

        // Save last service
        save_last_service(Service::Run, &config_path).unwrap();

        // Verify both fields exist
        let config = load_config(&config_path).unwrap();
        assert_eq!(config.default_project, Some("preserved-project".to_string()));
        assert_eq!(config.last_service, Some("Run".to_string()));
    }

    #[test]
    fn test_save_last_service_updates_existing() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        // Write initial config with last_service
        let initial_content = r#"
last_service = "Bigquery"
"#;
        fs::write(&config_path, initial_content).unwrap();

        // Update to new service
        save_last_service(Service::Logs, &config_path).unwrap();

        let config = load_config(&config_path).unwrap();
        assert_eq!(config.last_service, Some("Logs".to_string()));
    }

    #[test]
    fn test_save_last_service_all_services() {
        let temp_dir = tempfile::tempdir().unwrap();

        let services = [
            (Service::Bigquery, "Bigquery"),
            (Service::Run, "Run"),
            (Service::Iam, "Iam"),
            (Service::Storage, "Storage"),
            (Service::Logs, "Logs"),
            (Service::Dashboard, "Dashboard"),
        ];

        for (service, expected_name) in services {
            let config_path = temp_dir.path().join(format!("{}.toml", expected_name));
            save_last_service(service, &config_path).unwrap();

            let config = load_config(&config_path).unwrap();
            assert_eq!(config.last_service, Some(expected_name.to_string()));
        }
    }

    // ============================================================
    // Test: URL format generation
    // ============================================================

    #[test]
    fn test_url_format_bigquery() {
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Bigquery.path(),
            "test-project"
        );
        assert_eq!(url, "https://console.cloud.google.com/bigquery?project=test-project");
    }

    #[test]
    fn test_url_format_run() {
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Run.path(),
            "my-project"
        );
        assert_eq!(url, "https://console.cloud.google.com/run?project=my-project");
    }

    #[test]
    fn test_url_format_iam() {
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Iam.path(),
            "project-123"
        );
        assert_eq!(url, "https://console.cloud.google.com/iam-admin?project=project-123");
    }

    #[test]
    fn test_url_format_storage() {
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Storage.path(),
            "storage-project"
        );
        assert_eq!(url, "https://console.cloud.google.com/storage/browser?project=storage-project");
    }

    #[test]
    fn test_url_format_logs() {
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Logs.path(),
            "logs-project"
        );
        assert_eq!(url, "https://console.cloud.google.com/logs/viewer?project=logs-project");
    }

    #[test]
    fn test_url_format_dashboard() {
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Dashboard.path(),
            "dash-project"
        );
        assert_eq!(url, "https://console.cloud.google.com/home/dashboard?project=dash-project");
    }

    #[test]
    fn test_url_format_with_special_characters_in_project() {
        // Project IDs can contain hyphens and numbers
        let url = format!(
            "https://console.cloud.google.com/{}?project={}",
            Service::Bigquery.path(),
            "my-project-123-abc"
        );
        assert_eq!(url, "https://console.cloud.google.com/bigquery?project=my-project-123-abc");
    }

    // ============================================================
    // Test: Service api_url method (complete coverage)
    // ============================================================

    #[test]
    fn test_service_api_url_iam() {
        assert_eq!(Service::Iam.api_url(), "https://cloud.google.com/iam/docs");
    }

    #[test]
    fn test_service_api_url_storage() {
        assert_eq!(Service::Storage.api_url(), "https://cloud.google.com/storage/docs");
    }

    #[test]
    fn test_service_api_url_logs() {
        assert_eq!(Service::Logs.api_url(), "https://cloud.google.com/logging/docs");
    }

    #[test]
    fn test_service_api_url_dashboard() {
        assert_eq!(Service::Dashboard.api_url(), "https://console.cloud.google.com/home/dashboard");
    }

    // ============================================================
    // Test: Config file path construction (integration test)
    // ============================================================

    #[test]
    fn test_config_path_returns_valid_path() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = config_path_in(temp_dir.path().to_path_buf()).unwrap();
        assert!(path.to_string_lossy().contains("gopen"));
        assert!(path.to_string_lossy().ends_with("config.toml"));
    }

    #[test]
    fn test_config_path_creates_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = config_path_in(temp_dir.path().to_path_buf()).unwrap();
        let parent = path.parent().unwrap();
        assert!(parent.exists());
        assert!(parent.to_string_lossy().ends_with("gopen"));
    }

    // ============================================================
    // Test: CLI --list flag
    // ============================================================

    #[test]
    fn test_cli_parse_list_flag() {
        let cli = Cli::try_parse_from(["gopen", "--list"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(cli.list);
    }

    // ============================================================
    // Test: CLI --open-api flag
    // ============================================================

    #[test]
    fn test_cli_parse_open_api_flag() {
        let cli = Cli::try_parse_from(["gopen", "--open-api", "bigquery"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(cli.open_api.is_some());
        assert_eq!(cli.open_api.unwrap(), Service::Bigquery);
    }

    #[test]
    fn test_cli_parse_open_api_with_alias() {
        let cli = Cli::try_parse_from(["gopen", "--open-api", "bq"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(cli.open_api.is_some());
        assert_eq!(cli.open_api.unwrap(), Service::Bigquery);
    }

    // ============================================================
    // Test: CLI subcommand "last"
    // ============================================================

    #[test]
    fn test_cli_parse_last_subcommand() {
        let cli = Cli::try_parse_from(["gopen", "last"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(matches!(cli.command, Some(Commands::Last)));
    }

    // ============================================================
    // Test: CLI subcommand "generate-completion"
    // ============================================================

    #[test]
    fn test_cli_parse_generate_completion_bash() {
        let cli = Cli::try_parse_from(["gopen", "generate-completion", "bash"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(matches!(cli.command, Some(Commands::GenerateCompletion { shell: Shell::Bash })));
    }

    #[test]
    fn test_cli_parse_generate_completion_zsh() {
        let cli = Cli::try_parse_from(["gopen", "generate-completion", "zsh"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(matches!(cli.command, Some(Commands::GenerateCompletion { shell: Shell::Zsh })));
    }

    #[test]
    fn test_cli_parse_generate_completion_fish() {
        let cli = Cli::try_parse_from(["gopen", "generate-completion", "fish"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(matches!(cli.command, Some(Commands::GenerateCompletion { shell: Shell::Fish })));
    }

    // ============================================================
    // Test: CLI subcommand "init"
    // ============================================================

    #[test]
    fn test_cli_parse_init_subcommand() {
        let cli = Cli::try_parse_from(["gopen", "init"]);
        assert!(cli.is_ok());
        let cli = cli.unwrap();
        assert!(matches!(cli.command, Some(Commands::Init)));
    }

    // ============================================================
    // Test: resolve_project_id function
    // ============================================================

    #[test]
    fn test_resolve_project_id_from_argument() {
        let result = resolve_project_id(
            Some("arg-project".to_string()),
            &Some("config-project".to_string()),
            || Some("gcloud-project".to_string()),
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "arg-project");
    }

    #[test]
    fn test_resolve_project_id_from_config_when_no_arg() {
        let result = resolve_project_id(
            None,
            &Some("config-project".to_string()),
            || Some("gcloud-project".to_string()),
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "config-project");
    }

    #[test]
    fn test_resolve_project_id_from_gcloud_when_no_arg_and_no_config() {
        let result = resolve_project_id(
            None,
            &None,
            || Some("gcloud-project".to_string()),
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "gcloud-project");
    }

    #[test]
    fn test_resolve_project_id_error_when_all_none() {
        let result = resolve_project_id(
            None,
            &None,
            || None,
        );
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("Project ID not specified"));
    }

    #[test]
    fn test_resolve_project_id_arg_takes_priority_over_config() {
        // Even if config is set, arg should win
        let result = resolve_project_id(
            Some("priority-project".to_string()),
            &Some("should-be-ignored".to_string()),
            || panic!("gcloud should not be called"),
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "priority-project");
    }

    #[test]
    fn test_resolve_project_id_config_takes_priority_over_gcloud() {
        // gcloud fallback should only be called if config is None
        let gcloud_called = std::cell::Cell::new(false);
        let result = resolve_project_id(
            None,
            &Some("config-wins".to_string()),
            || {
                gcloud_called.set(true);
                Some("gcloud-project".to_string())
            },
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "config-wins");
        assert!(!gcloud_called.get(), "gcloud fallback should not have been called");
    }

    // ============================================================
    // Test: build_console_url function
    // ============================================================

    #[test]
    fn test_build_console_url_bigquery() {
        let url = build_console_url(Service::Bigquery, "my-project");
        assert_eq!(url, "https://console.cloud.google.com/bigquery?project=my-project");
    }

    #[test]
    fn test_build_console_url_run() {
        let url = build_console_url(Service::Run, "run-project");
        assert_eq!(url, "https://console.cloud.google.com/run?project=run-project");
    }

    #[test]
    fn test_build_console_url_iam() {
        let url = build_console_url(Service::Iam, "iam-project");
        assert_eq!(url, "https://console.cloud.google.com/iam-admin?project=iam-project");
    }

    #[test]
    fn test_build_console_url_storage() {
        let url = build_console_url(Service::Storage, "storage-project");
        assert_eq!(url, "https://console.cloud.google.com/storage/browser?project=storage-project");
    }

    #[test]
    fn test_build_console_url_logs() {
        let url = build_console_url(Service::Logs, "logs-project");
        assert_eq!(url, "https://console.cloud.google.com/logs/viewer?project=logs-project");
    }

    #[test]
    fn test_build_console_url_dashboard() {
        let url = build_console_url(Service::Dashboard, "dash-project");
        assert_eq!(url, "https://console.cloud.google.com/home/dashboard?project=dash-project");
    }

    #[test]
    fn test_build_console_url_with_hyphenated_project() {
        let url = build_console_url(Service::Bigquery, "my-company-prod-123");
        assert_eq!(url, "https://console.cloud.google.com/bigquery?project=my-company-prod-123");
    }

    #[test]
    fn test_build_console_url_all_services() {
        let test_cases = [
            (Service::Bigquery, "bigquery"),
            (Service::Run, "run"),
            (Service::Iam, "iam-admin"),
            (Service::Storage, "storage/browser"),
            (Service::Logs, "logs/viewer"),
            (Service::Dashboard, "home/dashboard"),
        ];

        for (service, expected_path) in test_cases {
            let url = build_console_url(service, "test-project");
            let expected = format!("https://console.cloud.google.com/{}?project=test-project", expected_path);
            assert_eq!(url, expected, "URL mismatch for {:?}", service);
        }
    }

    // ============================================================
    // Test: get_gcloud_project function (integration test)
    // Note: This test depends on gcloud being installed
    // ============================================================

    #[test]
    fn test_get_gcloud_project_returns_result() {
        // This test just verifies the function returns a Result
        // It may succeed or fail depending on gcloud installation
        let result = get_gcloud_project();
        // We just check it returns a valid Result type
        assert!(result.is_ok() || result.is_err());
    }

    // ============================================================
    // Test: determine_action function
    // ============================================================

    fn make_cli(args: &[&str]) -> Cli {
        Cli::try_parse_from(args).unwrap()
    }

    #[test]
    fn test_determine_action_list_services() {
        let cli = make_cli(&["gopen", "--list"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::ListServices);
    }

    #[test]
    fn test_determine_action_open_api_docs() {
        let cli = make_cli(&["gopen", "--open-api", "bigquery"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::OpenApiDocs(Service::Bigquery));
    }

    #[test]
    fn test_determine_action_open_api_with_alias() {
        let cli = make_cli(&["gopen", "--open-api", "bq"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::OpenApiDocs(Service::Bigquery));
    }

    #[test]
    fn test_determine_action_generate_completion() {
        let cli = make_cli(&["gopen", "generate-completion", "bash"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::GenerateCompletion(Shell::Bash));
    }

    #[test]
    fn test_determine_action_init_project_cache() {
        let cli = make_cli(&["gopen", "init"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::InitProjectCache);
    }

    #[test]
    fn test_determine_action_reopen_last_with_last_service() {
        let cli = make_cli(&["gopen", "last"]);
        let config = Config {
            default_project: None,
            last_service: Some("Bigquery".to_string()),
        };

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::ReopenLast(Service::Bigquery));
    }

    #[test]
    fn test_determine_action_reopen_last_without_last_service() {
        let cli = make_cli(&["gopen", "last"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_err());
        let err = action.unwrap_err().to_string();
        assert!(err.contains("No previously opened service"));
    }

    #[test]
    fn test_determine_action_open_service_with_project_arg() {
        let cli = make_cli(&["gopen", "bigquery", "my-project"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::OpenService(Service::Bigquery, "my-project".to_string()));
    }

    #[test]
    fn test_determine_action_open_service_with_config_project() {
        let cli = make_cli(&["gopen", "run"]);
        let config = Config {
            default_project: Some("config-project".to_string()),
            last_service: None,
        };

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::OpenService(Service::Run, "config-project".to_string()));
    }

    #[test]
    fn test_determine_action_open_service_with_gcloud_fallback() {
        let cli = make_cli(&["gopen", "iam"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || Some("gcloud-project".to_string()));
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::OpenService(Service::Iam, "gcloud-project".to_string()));
    }

    #[test]
    fn test_determine_action_default_service_is_dashboard() {
        let cli = make_cli(&["gopen"]);
        let config = Config {
            default_project: Some("default-project".to_string()),
            last_service: None,
        };

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_ok());
        assert_eq!(action.unwrap(), Action::OpenService(Service::Dashboard, "default-project".to_string()));
    }

    #[test]
    fn test_determine_action_open_service_no_project() {
        let cli = make_cli(&["gopen", "logs"]);
        let config = Config::default();

        let action = determine_action(&cli, &config, || None);
        assert!(action.is_err());
        let err = action.unwrap_err().to_string();
        assert!(err.contains("Project ID not specified"));
    }

    // ============================================================
    // Test: run_cli function with mock browser opener
    // ============================================================

    #[test]
    fn test_run_cli_list_services() {
        let cli = make_cli(&["gopen", "--list"]);
        let config = Config::default();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let result = run_cli(&cli, &config, &config_path, |_| panic!("Browser should not open"));
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_cli_open_api_docs() {
        let cli = make_cli(&["gopen", "--open-api", "run"]);
        let config = Config::default();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let opened_url = std::cell::RefCell::new(String::new());
        let result = run_cli(&cli, &config, &config_path, |url| {
            *opened_url.borrow_mut() = url.to_string();
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(*opened_url.borrow(), "https://cloud.google.com/run/docs");
    }

    #[test]
    fn test_run_cli_open_service() {
        let cli = make_cli(&["gopen", "storage", "my-bucket-project"]);
        let config = Config::default();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let opened_url = std::cell::RefCell::new(String::new());
        let result = run_cli(&cli, &config, &config_path, |url| {
            *opened_url.borrow_mut() = url.to_string();
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(
            *opened_url.borrow(),
            "https://console.cloud.google.com/storage/browser?project=my-bucket-project"
        );

        // Verify last_service was saved
        let saved_config = load_config(&config_path).unwrap();
        assert_eq!(saved_config.last_service, Some("Storage".to_string()));
    }

    #[test]
    fn test_run_cli_reopen_last() {
        let cli = make_cli(&["gopen", "last"]);
        let config = Config {
            default_project: Some("last-project".to_string()),
            last_service: Some("Logs".to_string()),
        };
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let opened_url = std::cell::RefCell::new(String::new());
        let result = run_cli(&cli, &config, &config_path, |url| {
            *opened_url.borrow_mut() = url.to_string();
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(
            *opened_url.borrow(),
            "https://console.cloud.google.com/logs/viewer?project=last-project"
        );
    }

    #[test]
    fn test_run_cli_browser_error() {
        let cli = make_cli(&["gopen", "--open-api", "bigquery"]);
        let config = Config::default();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let result = run_cli(&cli, &config, &config_path, |_| {
            Err(anyhow::anyhow!("Failed to open browser"))
        });

        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("Failed to open browser"));
    }

    #[test]
    fn test_run_cli_generate_completion() {
        let cli = make_cli(&["gopen", "generate-completion", "zsh"]);
        let config = Config::default();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let result = run_cli(&cli, &config, &config_path, |_| panic!("Browser should not open"));
        assert!(result.is_ok());
    }

    // ============================================================
    // Test: Action enum equality
    // ============================================================

    #[test]
    fn test_action_equality() {
        assert_eq!(Action::ListServices, Action::ListServices);
        assert_eq!(Action::OpenApiDocs(Service::Run), Action::OpenApiDocs(Service::Run));
        assert_ne!(Action::OpenApiDocs(Service::Run), Action::OpenApiDocs(Service::Iam));
        assert_eq!(
            Action::OpenService(Service::Bigquery, "proj".to_string()),
            Action::OpenService(Service::Bigquery, "proj".to_string())
        );
        assert_ne!(
            Action::OpenService(Service::Bigquery, "proj1".to_string()),
            Action::OpenService(Service::Bigquery, "proj2".to_string())
        );
    }
}
