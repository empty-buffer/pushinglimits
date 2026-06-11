use mongodb::bson::{doc, oid::ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fmt;

pub const FILE_CONFIG_VERSION: &str = "v0.0.0";

fn default_config_version() -> String {
    FILE_CONFIG_VERSION.to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ConfigSource {
    File,
    Stored,
}

impl fmt::Display for ConfigSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File => write!(f, "File"),
            Self::Stored => write!(f, "Stored"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct LoadConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    #[serde(default = "default_config_version")]
    pub version: String,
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
    pub config_source: ConfigSource,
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
pub struct SavedTestResult {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub date_of_test: String,
    pub source: ConfigSource,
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
    pub response_codes: BTreeMap<String, u32>,
    pub start_time: String,
    pub end_time: String,
}

const SENSITIVE_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "x-security-key",
    "x-api-key",
    "api-key",
    "x-auth-token",
    "x-access-token",
    "x-csrf-token",
];

fn is_sensitive_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SENSITIVE_HEADERS.contains(&lower.as_str())
        || lower.ends_with("-key")
        || lower.contains("secret")
        || lower.contains("password")
}

const MASKED_VALUE: &str = "*****";

fn redact_config_for_storage(config: &TestConfig) -> TestConfig {
    let mut redacted = config.clone();

    if let Some(headers) = &config.headers {
        let masked: HashMap<String, String> = headers
            .iter()
            .map(|(name, value)| {
                if is_sensitive_header(name) {
                    (name.clone(), MASKED_VALUE.to_string())
                } else {
                    (name.clone(), value.clone())
                }
            })
            .collect();

        redacted.headers = Some(masked);
    }

    redacted
}

impl SavedTestResult {
    pub fn from_test_result(result: &TestResult) -> Self {
        let response_codes = result
            .response_codes
            .iter()
            .map(|(code, count)| (code.to_string(), *count))
            .collect();

        Self {
            id: None,
            date_of_test: result.start_time.clone(),
            source: result.config_source,
            test_config: redact_config_for_storage(&result.test_config),
            total_requests: result.total_requests,
            successful_requests: result.successful_requests,
            failed_requests: result.failed_requests,
            avg_duration: result.avg_duration,
            min_duration: result.min_duration,
            max_duration: result.max_duration,
            success_rate: result.success_rate,
            throughput: result.throughput,
            response_codes,
            start_time: result.start_time.clone(),
            end_time: result.end_time.clone(),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_sensitive_headers_from_saved_result() {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        headers.insert("Authorization".to_string(), "Bearer secret".to_string());
        headers.insert("X-Security-Key".to_string(), "abc123".to_string());

        let config = TestConfig {
            id: None,
            name: "test".to_string(),
            version: "v0.0.0".to_string(),
            endpoint: "http://example.com".to_string(),
            method: "POST".to_string(),
            headers: Some(headers),
            body: None,
            concurrent_requests: 1,
            duration_seconds: 1,
            request_per_second: None,
        };

        let result = TestResult {
            config_source: ConfigSource::File,
            test_config: config,
            total_requests: 1,
            successful_requests: 1,
            failed_requests: 0,
            avg_duration: 0.1,
            min_duration: 0.1,
            max_duration: 0.1,
            success_rate: 1.0,
            throughput: 1.0,
            response_codes: BTreeMap::new(),
            start_time: "2026-01-01T00:00:00Z".to_string(),
            end_time: "2026-01-01T00:00:01Z".to_string(),
        };

        let saved = SavedTestResult::from_test_result(&result);
        let headers = saved.test_config.headers.unwrap();

        assert_eq!(headers.len(), 3);
        assert_eq!(headers.get("Content-Type").unwrap(), "application/json");
        assert_eq!(headers.get("Authorization").unwrap(), MASKED_VALUE);
        assert_eq!(headers.get("X-Security-Key").unwrap(), MASKED_VALUE);
    }
}
