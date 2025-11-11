mod config;
mod runner;

use clap::Parser;
use tracing::info;
use tracing_subscriber;

#[derive(Debug, Clone, Parser)]
pub struct Args {
    #[arg(long, default_value = "mongodb://localhost:27017")]
    pub mongodb_uri: String,

    #[arg(long, default_value = "test_db")]
    pub database_name: String,

    #[arg(long, default_value = "test_configs")]
    pub collection_name: String,

    #[arg(long, default_value = "http://localhost:8080")]
    pub endpoint: String,

    #[arg(long, default_value = "GET")]
    pub method: String,

    #[arg(long, default_value = "5000")]
    pub rps: u32,

    #[arg(long, default_value = "10")]
    pub duration: u32,

    #[arg(long, default_value = "100")]
    pub concurrent: u32,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    info!(
        "Starting API tester with {} RPS for {} seconds with {} concurrent requests",
        args.rps, args.duration, args.concurrent
    );

    // Initialize tester
    let tester = runner::APITester::new(
        &args.mongodb_uri,
        &args.database_name,
        &args.collection_name,
    )
    .await?;

    // Create test configuration
    let config = config::TestConfig {
        id: None,
        name: "Test Configuration".to_string(),
        endpoint: args.endpoint,
        method: args.method,
        headers: None,
        body: None,
        concurrent_requests: args.concurrent,
        duration_seconds: args.duration,
        rate_limit: Some(args.rps),
    };

    // Save configuration
    let config_id = tester.save_config(&config).await?;
    info!("Saved configuration with ID: {}", config_id);

    // Load configuration
    let loaded_config = tester.load_config(config_id).await?;
    info!("Loaded configuration: {:?}", loaded_config);

    // Run test
    let result = tester.run_test(&loaded_config).await?;

    // Print results
    println!("\n=== Test Results ===");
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

    // Print metrics
    // println!("\n=== Metrics ===");
    // tester.print_metrics().await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_api_tester_creation() {
        let tester =
            runner::APITester::new("mongodb://localhost:27017", "test_db", "test_configs").await;
        assert!(tester.is_ok());
    }

    #[tokio::test]
    async fn test_config_save_and_load() {
        let tester = runner::APITester::new("mongodb://localhost:27017", "test_db", "test_configs")
            .await
            .unwrap();

        let config = config::TestConfig {
            id: None,
            name: "Test Config".to_string(),
            endpoint: "http://example.com".to_string(),
            method: "GET".to_string(),
            headers: None,
            body: None,
            concurrent_requests: 10,
            duration_seconds: 5,
            rate_limit: Some(100),
        };

        let id = tester.save_config(&config).await.unwrap();
        let loaded_config = tester.load_config(id).await.unwrap();

        assert_eq!(loaded_config.name, "Test Config");
        assert_eq!(loaded_config.endpoint, "http://example.com");
    }
}
