use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCurl {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TestConfigOutput {
    pub name: String,
    pub endpoint: String,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub concurrent_requests: u32,
    pub duration_seconds: u32,
    pub request_per_second: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadTestDefaults {
    pub concurrent_requests: u32,
    pub duration_seconds: u32,
    pub request_per_second: u32,
}

impl Default for LoadTestDefaults {
    fn default() -> Self {
        Self {
            concurrent_requests: 1,
            duration_seconds: 1,
            request_per_second: 1,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    EmptyInput,
    MissingUrl,
    InvalidHeader { header: String },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "empty curl command"),
            Self::MissingUrl => write!(f, "could not find URL in curl command"),
            Self::InvalidHeader { header } => {
                write!(f, "invalid header (expected 'Name: value'): {header}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_curl(input: &str) -> Result<ParsedCurl, ParseError> {
    let normalized = normalize_input(input);
    if normalized.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    let rest = normalized
        .strip_prefix("curl")
        .map(str::trim)
        .unwrap_or(normalized.as_str());

    let tokens = tokenize(rest);
    let mut url = None;
    let mut method = None;
    let mut headers = HashMap::new();
    let mut body = None;

    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        match token.as_str() {
            "-X" | "--request" => {
                i += 1;
                method = tokens.get(i).cloned();
            }
            "-H" | "--header" => {
                i += 1;
                let header = tokens.get(i).ok_or_else(|| ParseError::InvalidHeader {
                    header: String::new(),
                })?;
                let (name, value) = parse_header(header)?;
                headers.insert(name, value);
            }
            "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-ascii" => {
                i += 1;
                body = tokens.get(i).cloned();
            }
            "--url" => {
                i += 1;
                if let Some(raw) = tokens.get(i) {
                    url = Some(normalize_url(raw));
                }
            }
            "-G" | "--get" => {
                method = Some("GET".to_string());
            }
            flag if flag.starts_with('-') => {}
            value if looks_like_url(value) => {
                if url.is_none() {
                    url = Some(normalize_url(value));
                }
            }
            _ => {}
        }
        i += 1;
    }

    let url = url.ok_or(ParseError::MissingUrl)?;
    let method = method.unwrap_or_else(|| {
        if body.is_some() {
            "POST".to_string()
        } else {
            "GET".to_string()
        }
    });

    Ok(ParsedCurl {
        url,
        method: method.to_uppercase(),
        headers,
        body,
    })
}

pub fn build_config(
    parsed: &ParsedCurl,
    name: Option<&str>,
    defaults: LoadTestDefaults,
) -> TestConfigOutput {
    let derived_name = name.map(str::to_string).unwrap_or_else(|| {
        format!(
            "{} {}",
            parsed.method,
            url_path(&parsed.url).unwrap_or_else(|| parsed.url.clone())
        )
    });

    let headers = if parsed.headers.is_empty() {
        None
    } else {
        Some(parsed.headers.clone())
    };

    TestConfigOutput {
        name: derived_name,
        endpoint: parsed.url.clone(),
        method: parsed.method.clone(),
        headers,
        body: parsed.body.clone(),
        concurrent_requests: defaults.concurrent_requests,
        duration_seconds: defaults.duration_seconds,
        request_per_second: defaults.request_per_second,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportResult {
    pub source: PathBuf,
    pub output: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ImportError {
    Parse { source: PathBuf, message: String },
    Io { source: PathBuf, message: String },
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse { source, message } => {
                write!(f, "{}: {message}", source.display())
            }
            Self::Io { source, message } => {
                write!(f, "{}: {message}", source.display())
            }
        }
    }
}

impl std::error::Error for ImportError {}

pub fn unique_config_path(config_dir: &Path, base_slug: &str) -> PathBuf {
    let first = config_dir.join(format!("{base_slug}.json"));
    if !first.exists() {
        return first;
    }

    let mut index = 2;
    loop {
        let candidate = config_dir.join(format!("{base_slug}_{index}.json"));
        if !candidate.exists() {
            return candidate;
        }
        index += 1;
    }
}

pub fn write_config(path: &Path, config: &TestConfigOutput) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(config).map_err(|err| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, err)
    })?;
    fs::write(path, format!("{json}\n"))
}

pub fn import_file(
    source: &Path,
    config_dir: &Path,
    defaults: LoadTestDefaults,
) -> Result<ImportResult, ImportError> {
    let curl_input = fs::read_to_string(source).map_err(|err| ImportError::Io {
        source: source.to_path_buf(),
        message: err.to_string(),
    })?;

    let parsed = parse_curl(&curl_input).map_err(|err| ImportError::Parse {
        source: source.to_path_buf(),
        message: err.to_string(),
    })?;

    let config = build_config(&parsed, None, defaults);

    let base_slug = source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(slugify_name)
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| slugify_name(&config.name));

    fs::create_dir_all(config_dir).map_err(|err| ImportError::Io {
        source: source.to_path_buf(),
        message: err.to_string(),
    })?;

    let output = unique_config_path(config_dir, &base_slug);
    write_config(&output, &config).map_err(|err| ImportError::Io {
        source: source.to_path_buf(),
        message: err.to_string(),
    })?;

    fs::remove_file(source).map_err(|err| ImportError::Io {
        source: source.to_path_buf(),
        message: format!("wrote {} but failed to delete import file: {err}", output.display()),
    })?;

    Ok(ImportResult {
        source: source.to_path_buf(),
        output,
    })
}

pub fn import_dir(
    import_dir: &Path,
    config_dir: &Path,
    defaults: LoadTestDefaults,
) -> Result<Vec<ImportResult>, Vec<ImportError>> {
    if !import_dir.exists() {
        fs::create_dir_all(import_dir).map_err(|err| {
            vec![ImportError::Io {
                source: import_dir.to_path_buf(),
                message: err.to_string(),
            }]
        })?;
        return Ok(Vec::new());
    }

    let mut sources: Vec<PathBuf> = fs::read_dir(import_dir)
        .map_err(|err| {
            vec![ImportError::Io {
                source: import_dir.to_path_buf(),
                message: err.to_string(),
            }]
        })?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();

    sources.sort();

    let mut results = Vec::new();
    let mut errors = Vec::new();

    for source in sources {
        match import_file(&source, config_dir, defaults.clone()) {
            Ok(result) => results.push(result),
            Err(err) => errors.push(err),
        }
    }

    if errors.is_empty() {
        Ok(results)
    } else {
        Err(errors)
    }
}

pub fn slugify_name(name: &str) -> String {
    let mut slug = String::new();
    let mut last_was_sep = false;

    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_was_sep = false;
        } else if !last_was_sep {
            slug.push('_');
            last_was_sep = true;
        }
    }

    slug.trim_matches('_').to_string()
}

fn normalize_input(input: &str) -> String {
    input
        .lines()
        .map(|line| line.trim_end_matches('\\').trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for ch in input.chars() {
        match ch {
            '\'' if !in_double => {
                in_single = !in_single;
            }
            '"' if !in_single => {
                in_double = !in_double;
            }
            ' ' | '\t' if !in_single && !in_double => {
                if !current.is_empty() {
                    tokens.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(ch),
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}

fn looks_like_url(value: &str) -> bool {
    if value.starts_with("http://") || value.starts_with("https://") {
        return true;
    }

    !value.starts_with('-') && value.contains('/')
}

fn normalize_url(url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("http://{url}")
    }
}

fn parse_header(header: &str) -> Result<(String, String), ParseError> {
    let (name, value) = header
        .split_once(':')
        .ok_or_else(|| ParseError::InvalidHeader {
            header: header.to_string(),
        })?;

    Ok((name.trim().to_string(), value.trim().to_string()))
}

fn url_path(url: &str) -> Option<String> {
    let without_scheme = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;

    let path_start = without_scheme.find('/')?;
    Some(without_scheme[path_start..].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_post_with_headers_and_body() {
        let curl = r#"curl 'http://localhost:8015/v3/issues' \
  -X POST \
  -H 'Content-Type: application/json' \
  -H 'X-Security-Key: secret' \
  -d '{"filter":[]}'"#;

        let parsed = parse_curl(curl).unwrap();
        assert_eq!(parsed.url, "http://localhost:8015/v3/issues");
        assert_eq!(parsed.method, "POST");
        assert_eq!(
            parsed.headers.get("Content-Type"),
            Some(&"application/json".to_string())
        );
        assert_eq!(parsed.body.as_deref(), Some("{\"filter\":[]}"));
    }

    #[test]
    fn defaults_method_to_post_when_body_present() {
        let curl = "curl http://localhost/items -d '{}'";
        let parsed = parse_curl(curl).unwrap();
        assert_eq!(parsed.method, "POST");
    }

    #[test]
    fn builds_config_with_default_load_params() {
        let parsed = parse_curl("curl http://localhost/health").unwrap();
        let config = build_config(&parsed, None, LoadTestDefaults::default());

        assert_eq!(config.name, "GET /health");
        assert_eq!(config.concurrent_requests, 1);
        assert_eq!(config.duration_seconds, 1);
        assert_eq!(config.request_per_second, 1);
    }

    #[test]
    fn slugify_replaces_non_alphanumeric() {
        assert_eq!(slugify_name("POST /v3/issues"), "post_v3_issues");
    }

    #[test]
    fn unique_config_path_adds_index_when_exists() {
        let dir = std::env::temp_dir().join("pushtolimits_curl_import_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("new.json"), "{}").unwrap();
        fs::write(dir.join("new_2.json"), "{}").unwrap();

        assert_eq!(
            unique_config_path(&dir, "new"),
            dir.join("new_3.json")
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_url_without_scheme_after_location() {
        let curl = r#"curl --location 'localhost:8015/v3/issues' \
  --header 'Content-Type: application/json' \
  --data '{"filter":[]}'"#;

        let parsed = parse_curl(curl).unwrap();
        assert_eq!(parsed.url, "http://localhost:8015/v3/issues");
        assert_eq!(parsed.method, "POST");
    }
}
