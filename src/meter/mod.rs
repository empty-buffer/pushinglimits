pub mod config;
pub mod error;

use config::{LoadConfig, TestConfig};
use error::Result;
use serde_json;
use std::fs;

pub fn load_from_file(path: String) -> Result<TestConfig> {
    let file_contents = fs::read_to_string(path)?;

    let data: TestConfig = serde_json::from_str(&file_contents)?;

    println!("{:?}", data);

    Ok(data)
}

pub fn load_id(id: String) -> Result<LoadConfig> {
    let data: LoadConfig = serde_json::from_str(&id)?;

    println!("{:?}", data);

    Ok(data)
}
