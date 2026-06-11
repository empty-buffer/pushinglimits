mod config;
mod edit;
mod error;
mod menu;
mod meter;
mod runner;

use std::sync::Arc;

use clap::Parser;
use error::Result;
use meter::config::{ConfigSource, TestConfig, TestResult};
use tracing::info;
use tracing_subscriber;

use crate::{config::config, error::Error};

/// Usage: cargo run -- --config-dir ./configs
///        cargo run -- --all
///        cargo run -- --config-name my_config
///        cargo run -- --edit
#[derive(Debug, Clone, Parser)]
pub struct Args {
    #[arg(long, default_value = "./configs")]
    pub config_dir: String,

    #[arg(long)]
    pub config_name: Option<String>,

    #[arg(long, help = "Run all configs without the interactive menu")]
    pub all: bool,

    #[arg(long, help = "Edit a stored configuration interactively")]
    pub edit: bool,
}

fn format_request_per_second(cfg: &TestConfig) -> String {
    cfg.request_per_second
        .map(|r| r.to_string())
        .unwrap_or_else(|| "unlimited".to_string())
}

fn format_duration_ms(seconds: f64) -> String {
    format!("{}ms", (seconds * 1000.0).round() as u64)
}

fn print_test_results(result: &TestResult) {
    let cfg = &result.test_config;
    let rps = format_request_per_second(cfg);

    println!("\n=== Test Results: {} ===", cfg.name);
    println!("Source: {}", result.config_source);
    println!("Version: {}", cfg.version);
    println!(
        "Configuration: {} Request Per Second for {} seconds with {} concurrent requests",
        rps, cfg.duration_seconds, cfg.concurrent_requests
    );
    println!("Request Per Second: {}", rps);
    println!("Concurrent Requests: {}", cfg.concurrent_requests);
    println!("Duration: {} seconds", cfg.duration_seconds);
    println!("Total Requests: {}", result.total_requests);
    println!("Successful Requests: {}", result.successful_requests);
    println!("Failed Requests: {}", result.failed_requests);
    println!("Response Codes:");
    if result.response_codes.is_empty() {
        println!("  (none)");
    } else {
        for (code, count) in &result.response_codes {
            let label = if *code == 0 {
                "network error".to_string()
            } else {
                code.to_string()
            };
            println!("  {}: {}", label, count);
        }
    }
    println!("Success Rate: {:.2}%", result.success_rate * 100.0);
    println!("Throughput: {:.2} req/s", result.throughput);
    println!("Average Duration: {}", format_duration_ms(result.avg_duration));
    println!("Min Duration: {}", format_duration_ms(result.min_duration));
    println!("Max Duration: {}", format_duration_ms(result.max_duration));
    println!("Start Time: {}", result.start_time);
    println!("End Time: {}", result.end_time);
}

async fn run_test(
    tester: Arc<runner::APITester>,
    cfg: TestConfig,
    source: ConfigSource,
    save_config: bool,
) -> Result<TestResult> {
    let rps = format_request_per_second(&cfg);

    info!(
        "Starting test '{}' with {} Request Per Second for {} seconds with {} concurrent requests",
        cfg.name, rps, cfg.duration_seconds, cfg.concurrent_requests
    );

    let result = tester.run_test(&cfg, source).await?;

    if save_config {
        match tester
            .save_config(&result.test_config, true)
            .await
        {
            Ok(config_id) => info!(
                "Saved configuration '{}' with ID: {}",
                result.test_config.name, config_id
            ),
            Err(err) => tracing::warn!(
                "Failed to save configuration '{}': {}",
                result.test_config.name, err
            ),
        }
    }

    match tester.save_result(&result).await {
        Ok(result_id) => info!(
            "Saved test result for '{}' with ID: {}",
            result.test_config.name, result_id
        ),
        Err(err) => tracing::warn!(
            "Failed to save test result for '{}': {}",
            result.test_config.name, err
        ),
    }

    Ok(result)
}

fn print_all_test_results(results: &[TestResult], failures: &[(String, String)]) {
    let completed = results.len();
    let failed = failures.len();
    let total = completed + failed;

    println!("\n=== All Test Results ({completed}/{total} completed) ===");

    if results.is_empty() {
        println!("No successful test results.");
    } else {
        let mut sorted = results.to_vec();
        sorted.sort_by(|a, b| a.test_config.name.cmp(&b.test_config.name));

        for result in &sorted {
            print_test_results(result);
        }
    }

    if !failures.is_empty() {
        println!("\n=== Failed Tests ({failed}) ===");
        for (name, err) in failures {
            println!("  {name}: {err}");
        }
    }
}

fn build_config_entries(
    file_configs: Vec<TestConfig>,
    stored_configs: Vec<TestConfig>,
) -> Vec<menu::ConfigEntry> {
    let mut entries: Vec<menu::ConfigEntry> = file_configs
        .into_iter()
        .map(|config| menu::ConfigEntry {
            config,
            source: ConfigSource::File,
        })
        .chain(stored_configs.into_iter().map(|config| menu::ConfigEntry {
            config,
            source: ConfigSource::Stored,
        }))
        .collect();

    entries.sort_by(|a, b| a.config.name.cmp(&b.config.name));
    entries
}

async fn run_configs(tester: Arc<runner::APITester>, entries: Vec<menu::ConfigEntry>) -> Result<()> {
    let mut handles = Vec::with_capacity(entries.len());

    for entry in entries {
        let name = entry.config.name.clone();
        let source = entry.source;
        let save_config = source == ConfigSource::File;
        let cfg = entry.config;
        let tester = Arc::clone(&tester);
        handles.push(tokio::spawn(async move {
            run_test(tester, cfg, source, save_config)
                .await
                .map_err(|err| (name, err.to_string()))
        }));
    }

    let mut results = Vec::with_capacity(handles.len());
    let mut failures = Vec::new();

    for handle in handles {
        match handle.await {
            Ok(Ok(result)) => results.push(result),
            Ok(Err((name, err))) => failures.push((name, err)),
            Err(err) => failures.push(("unknown".to_string(), err.to_string())),
        }
    }

    print_all_test_results(&results, &failures);

    if !failures.is_empty() {
        return Err(Error::Generic(format!("{} test(s) failed", failures.len())));
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    let conn = config::config().database_connection_string()?;

    let cfg = config();
    let tester = Arc::new(
        runner::APITester::new(
            &conn,
            &cfg.db_name,
            &cfg.db_collection_configs,
            &cfg.db_collection_results,
        )
        .await?,
    );

    if let Some(config_name) = &args.config_name {
        if config_name.is_empty() {
            return Err(Error::Generic(
                "Configuration name cannot be empty".to_string(),
            ));
        }

        let loaded_cfg = tester.load_config(config_name.clone()).await?;
        info!("Loaded configuration from database: {:?}", loaded_cfg);
        let entry = menu::ConfigEntry {
            config: loaded_cfg,
            source: ConfigSource::Stored,
        };
        return run_configs(tester, vec![entry]).await;
    }

    if args.edit {
        if !menu::is_interactive() {
            return Err(Error::Generic(
                "Edit mode requires an interactive terminal".to_string(),
            ));
        }

        let stored_configs = tester.list_configs().await?;
        let mut config = menu::select_stored_config(&stored_configs)?;
        edit::edit_stored_config(&mut config)?;
        tester.save_config(&config, false).await?;
        info!("Saved updated configuration '{}'", config.name);
        return Ok(());
    }

    let file_configs = meter::load_from_dir(&args.config_dir)?;
    let stored_configs = tester.list_configs().await?;

    if file_configs.is_empty() && stored_configs.is_empty() {
        return Err(Error::Generic(format!(
            "No test configurations found in '{}' or database",
            args.config_dir
        )));
    }

    info!(
        "Found {} file configuration(s) in '{}' and {} stored configuration(s)",
        file_configs.len(),
        args.config_dir,
        stored_configs.len()
    );

    let available = build_config_entries(file_configs, stored_configs);

    let entries = if args.all {
        available
    } else if menu::is_interactive() {
        match menu::select_configs(&available)? {
            menu::MenuSelection::All => available,
            menu::MenuSelection::Selected(picks) => picks,
        }
    } else {
        return Err(Error::Generic(
            "Non-interactive mode: pass --all to run every config".to_string(),
        ));
    };

    run_configs(tester, entries).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use meter::config::TestConfig;

    #[tokio::test]
    async fn test_api_tester_creation() {
        let tester = runner::APITester::new(
            "mongodb://localhost:27017",
            "test_db",
            "test_configs",
            "test_results",
        )
        .await;
        assert!(tester.is_ok());
    }

    #[tokio::test]
    async fn test_config_save_and_load() {
        let _ = runner::APITester::new(
            "mongodb://localhost:27017",
            "test_db",
            "test_configs",
            "test_results",
        )
        .await
        .unwrap();

        let config = TestConfig {
            id: None,
            name: "Test Config".to_string(),
            version: "v0.0.0".to_string(),
            endpoint: "http://example.com".to_string(),
            method: "GET".to_string(),
            headers: None,
            body: None,
            concurrent_requests: 10,
            duration_seconds: 5,
            request_per_second: Some(100),
        };

        println!("{:?}", config)

        // let id = tester.save_config(&config).await.unwrap();
        // let loaded_config = tester.load_config(id).await.unwrap();

        // assert_eq!(loaded_config.name, "Test Config");
        // assert_eq!(loaded_config.endpoint, "http://example.com");
    }
}
