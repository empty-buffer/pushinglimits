mod config;
mod error;
mod meter;
mod runner;

use clap::Parser;
use error::Result;
use tracing::info;
use tracing_subscriber;

use crate::{config::config, error::Error};

///Usage cargo run -- --config-path ./endpoint.json --config-name my_config
#[derive(Debug, Clone, Parser)]
pub struct Args {
    #[arg(long, default_value = "./endpoint.json")]
    pub config_path: String,

    #[arg(long)]
    pub config_name: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    let conn = config::config().database_connection_string()?;

    // Initialize tester
    let tester = runner::APITester::new(&conn, &config().db_name, &config().db_collection).await?;

    let cfg = if args.config_name.is_none() {
        meter::load_from_file(args.config_path)?
    } else {
        // Load configuration
        let config_name = args
            .config_name
            .clone()
            .ok_or(Error::EmptyTestConfiguration)?;
        if config_name.is_empty() {
            return Err(Error::Generic(
                "Configuration name cannot be empty".to_string(),
            ));
        }

        let loaded_cfg = tester.load_config(config_name).await?;

        info!("Loaded configuration: {:?}", loaded_cfg);
        loaded_cfg
    };

    let rps = cfg
        .request_per_second
        .map(|r| r.to_string())
        .unwrap_or_else(|| "unlimited".to_string());

    info!(
        "Starting API tester with {} RPS for {} seconds with {} concurrent requests",
        rps, cfg.duration_seconds, cfg.concurrent_requests
    );

    // Run test
    let result = tester.run_test(&cfg).await?;

    let cfg = &result.test_config;
    let rps = cfg
        .request_per_second
        .map(|r| r.to_string())
        .unwrap_or_else(|| "unlimited".to_string());

    // Print results
    println!("\n=== Test Results ===");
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
    println!("Success Rate: {:.2}%", result.success_rate * 100.0);
    println!("Throughput: {:.2} req/s", result.throughput);
    println!("Average Duration: {:.4}s", result.avg_duration);
    println!("Min Duration: {:.4}s", result.min_duration);
    println!("Max Duration: {:.4}s", result.max_duration);
    println!("Start Time: {}", result.start_time);
    println!("End Time: {}", result.end_time);

    // Save configuration
    if args.config_name.is_none() {
        let config_id = tester.save_config(&cfg).await?;
        info!("Saved configuration with ID: {}", config_id);
    }

    // Print metrics
    // println!("\n=== Metrics ===");
    // tester.print_metrics().await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use meter::config::TestConfig;

    #[tokio::test]
    async fn test_api_tester_creation() {
        let tester =
            runner::APITester::new("mongodb://localhost:27017", "test_db", "test_configs").await;
        assert!(tester.is_ok());
    }

    #[tokio::test]
    async fn test_config_save_and_load() {
        let _ = runner::APITester::new("mongodb://localhost:27017", "test_db", "test_configs")
            .await
            .unwrap();

        let config = TestConfig {
            id: None,
            name: "Test Config".to_string(),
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
