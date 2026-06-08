use mongodb::bson::{doc, oid::ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Serialize, Deserialize, Debug)]
pub struct LoadConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub endpoint: String,
    pub method: String,
    pub headers: Option<HashMap<String, String>>,
    pub body: Option<String>,
    pub concurrent_requests: u32,
    pub duration_seconds: u32,
    pub request_per_second: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub test_config: TestConfig,
    pub total_requests: u32,
    pub successful_requests: u32,
    pub failed_requests: u32,
    pub avg_duration: f64,
    pub min_duration: f64,
    pub max_duration: f64,
    pub success_rate: f64,
    pub throughput: f64,
    #[serde(default)]
    pub response_codes: BTreeMap<u16, u32>,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreRequestEnv {
    pub endpoint: String,
    pub method: String,
    pub headers: Option<HashMap<String, String>>,
    pub location: String, // "response", "cookie", or "header"
    pub path: String, // JSON path like "data.at" for response, cookie name for cookies, header name for headers
    pub set_env: String, // environment variable name
    #[serde(default)]
    pub cookie_attribute: Option<String>, // Optional: specify which part of cookie to extract (defaults to value)
}
