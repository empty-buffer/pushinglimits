pub mod error;
// mod
use error::Result;

// external
use core::time;
use futures::stream::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use mongodb::options::{ClientOptions, ReplaceOptions};
use mongodb::{Client, Collection, Database};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::time::{Duration, sleep};
use tracing::{error, info};

use crate::meter::config::{ConfigSource, SavedTestResult, TestConfig, TestResult};
use crate::runner::error::Error;

#[derive(Debug)]
pub struct APITester {
    client: Client,
    database: Database,
    configs_collection: Collection<TestConfig>,
    results_collection: Collection<SavedTestResult>,
}

impl APITester {
    pub async fn new(
        mongodb_uri: &str,
        database_name: &str,
        configs_collection_name: &str,
        results_collection_name: &str,
    ) -> Result<Self> {
        // let opts = ClientOptions::builder()
        //     .connect_timeout(time::Duration::new(5, 0))
        //     .hosts(hosts);

        // let client = Client::with_options(opts.build());

        let client = match Client::with_uri_str(mongodb_uri).await {
            Ok(client) => client,
            Err(err) => return Err(Error::Database(err.to_string())),
        };

        let database = client.database(database_name);
        let configs_collection = database.collection(configs_collection_name);
        let results_collection = database.collection(results_collection_name);

        Ok(APITester {
            client,
            database,
            configs_collection,
            results_collection,
        })
    }

    pub async fn save_config(&self, config: &TestConfig, preserve_version: bool) -> Result<ObjectId> {
        let filter = doc! {"name": &config.name};
        let mut to_save = config.clone();
        to_save.id = None;

        if preserve_version {
            if let Some(existing) = self.configs_collection.find_one(filter.clone(), None).await? {
                to_save.version = existing.version;
            }
        }

        let opts = ReplaceOptions::builder().upsert(true).build();
        let result = self
            .configs_collection
            .replace_one(filter, &to_save, opts)
            .await?;

        match result.upserted_id {
            Some(id) => Ok(id.as_object_id().unwrap()),
            None => self
                .load_config(config.name.clone())
                .await
                .map(|c| c.id.unwrap()),
        }
    }

    pub async fn list_configs(&self) -> Result<Vec<TestConfig>> {
        let mut configs: Vec<TestConfig> = self
            .configs_collection
            .find(None, None)
            .await?
            .try_collect()
            .await?;
        configs.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(configs)
    }

    pub async fn save_result(&self, result: &TestResult) -> Result<ObjectId> {
        let saved = SavedTestResult::from_test_result(result);
        let insert = self.results_collection.insert_one(&saved, None).await?;
        Ok(insert.inserted_id.as_object_id().unwrap())
    }

    pub async fn load_config(&self, name: String) -> Result<TestConfig> {
        let filter = doc! {"name": &name};
        let config = self.configs_collection.find_one(filter, None).await?;

        match config {
            Some(c) => Ok(c),
            None => {
                error!("Config with name: {} not found", name);
                Err(Error::ConfigNotFound)
            }
        }
    }

    pub async fn run_test(&self, config: &TestConfig, source: ConfigSource) -> Result<TestResult> {
        info!(
            "Starting test with {} concurrent requests for {} seconds",
            config.concurrent_requests, config.duration_seconds
        );

        let start_time = chrono::Utc::now().to_rfc3339();
        let start = tokio::time::Instant::now();

        // Create a semaphore to limit concurrent requests
        let semaphore = Arc::new(tokio::sync::Semaphore::new(
            config.concurrent_requests as usize,
        ));

        // Spawn tasks for concurrent requests
        let mut handles = Vec::new();

        for _ in 0..config.concurrent_requests {
            let client = reqwest::Client::new();
            let config = config.clone();
            let semaphore = semaphore.clone();
            // let metrics = self.metrics.clone();

            let handle = tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();

                let mut total_time = 0.0;
                let mut success_count = 0;
                let mut fail_count = 0;
                let mut request_durations = Vec::new();
                let mut response_codes = BTreeMap::new();

                loop {
                    let now = tokio::time::Instant::now();

                    let mut request_builder = client.request(
                        reqwest::Method::from_bytes(config.method.as_bytes())
                            .unwrap_or(reqwest::Method::GET),
                        &config.endpoint,
                    );

                    if let Some(headers) = &config.headers {
                        for (key, value) in headers {
                            request_builder = request_builder.header(key, value);
                        }
                    }

                    if let Some(body) = &config.body {
                        request_builder = request_builder.body(body.clone());
                    }

                    let response = request_builder.send().await;

                    let elapsed = now.elapsed().as_secs_f64();
                    request_durations.push(elapsed);

                    match response {
                        Ok(resp) => {
                            let status = resp.status().as_u16();
                            *response_codes.entry(status).or_insert(0) += 1;
                            success_count += 1;
                        }
                        Err(err) => {
                            *response_codes.entry(0).or_insert(0) += 1;
                            error!("{}", err);
                            fail_count += 1;
                        }
                    }

                    total_time += elapsed;

                    // Check if we've exceeded the test duration
                    if now.duration_since(start)
                        >= Duration::from_secs(config.duration_seconds as u64)
                    {
                        break;
                    }

                    // Rate limiting
                    if let Some(rps) = config.request_per_second {
                        let interval = Duration::from_secs(1) / rps;
                        sleep(interval).await;
                    }
                }

                // Update metrics
                // {
                //     let mut metrics = metrics.lock().await;
                //     metrics.total_requests += success_count as u64 + fail_count as u64;
                //     metrics.successful_requests += success_count as u64;
                //     metrics.failed_requests += fail_count as u64;
                //     metrics.request_durations.extend(request_durations);
                // }

                (success_count, fail_count, request_durations, response_codes)
            });

            handles.push(handle);
        }

        // Wait for all tasks to complete
        let mut total_requests = 0;
        let mut successful_requests = 0;
        let mut failed_requests = 0;
        let mut durations = Vec::new();
        let mut response_codes = BTreeMap::new();

        for handle in handles {
            let result = handle.await.unwrap();
            successful_requests += result.0;
            failed_requests += result.1;
            durations.extend(result.2);
            total_requests += result.0 + result.1;

            for (code, count) in result.3 {
                *response_codes.entry(code).or_insert(0) += count;
            }
        }

        let end_time = chrono::Utc::now().to_rfc3339();

        let avg_duration = durations.iter().sum::<f64>() / durations.len() as f64;
        let min_duration = durations.iter().fold(f64::MAX, |a, &b| a.min(b));
        let max_duration = durations.iter().fold(f64::MIN, |a, &b| a.max(b));
        let success_rate = successful_requests as f64 / total_requests as f64;
        let throughput = total_requests as f64 / config.duration_seconds as f64;

        let result = TestResult {
            config_source: source,
            test_config: config.clone(),
            total_requests,
            successful_requests,
            failed_requests,
            avg_duration,
            min_duration,
            max_duration,
            success_rate,
            throughput,
            response_codes,
            start_time,
            end_time,
        };

        info!("Test completed successfully");
        Ok(result)
    }

    // pub async fn get_metrics(&self) -> Metrics {
    //     self.metrics.lock().await.clone()
    // }

    // pub async fn print_metrics(&self) {
    //     // let metrics = self.metrics.lock().await;
    //     println!("Total Requests: {}", metrics.total_requests);
    //     println!("Successful Requests: {}", metrics.successful_requests);
    //     println!("Failed Requests: {}", metrics.failed_requests);
    //     println!("Active Requests: {}", metrics.active_requests);

    //     if !metrics.request_durations.is_empty() {
    //         let avg = metrics.request_durations.iter().sum::<f64>()
    //             / metrics.request_durations.len() as f64;
    //         let min = metrics
    //             .request_durations
    //             .iter()
    //             .fold(f64::MAX, |a, &b| a.min(b));
    //         let max = metrics
    //             .request_durations
    //             .iter()
    //             .fold(f64::MIN, |a, &b| a.max(b));
    //         println!("Avg Duration: {:.4}s", avg);
    //         println!("Min Duration: {:.4}s", min);
    //         println!("Max Duration: {:.4}s", max);
    //     }
    // }
}
