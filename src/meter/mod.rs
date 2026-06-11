pub mod config;
pub mod error;

use config::{LoadConfig, TestConfig, FILE_CONFIG_VERSION};
use error::Result;
use std::fs;
use std::path::Path;
use tracing::info;

pub fn load_from_file(path: impl AsRef<Path>) -> Result<TestConfig> {
    let path = path.as_ref();
    let file_contents = fs::read_to_string(path)?;
    let mut data: TestConfig = serde_json::from_str(&file_contents)?;
    data.version = FILE_CONFIG_VERSION.to_string();
    info!("Loaded config '{}' from {}", data.name, path.display());
    Ok(data)
}

pub fn load_from_dir(dir: &str) -> Result<Vec<TestConfig>> {
    let mut configs = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        configs.push(load_from_file(&path)?);
    }

    configs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(configs)
}

pub fn load_id(id: String) -> Result<LoadConfig> {
    let data: LoadConfig = serde_json::from_str(&id)?;

    println!("{:?}", data);

    Ok(data)
}
