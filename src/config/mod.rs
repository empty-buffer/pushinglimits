pub mod error;

use std::{env, str::FromStr, sync::OnceLock};

use error::{Error, Result};

pub struct Config {
    // Database
    pub db_url: String,
    pub db_user: String,
    pub db_password: String,
    pub db_name: String,
    pub db_collection_configs: String,
    pub db_collection_results: String,
}

pub fn config() -> &'static Config {
    static INSTANCE: OnceLock<Config> = OnceLock::new();

    INSTANCE.get_or_init(|| {
        Config::load_from_env()
            .unwrap_or_else(|ex| panic!("FATAL - WHILE LOADING CONF - Cause: {ex:?}"))
    })
}

impl Config {
    fn load_from_env() -> Result<Config> {
        Ok(Config {
            db_url: get_env("MONGO_DB_URL")?,
            db_user: get_env("MONGO_DB_USER")?,
            db_password: get_env("MONGO_DB_PASS")?,
            db_name: get_env("MONGO_DB_NAME")?,
            db_collection_configs: get_env("MONGO_DB_COLLECTION_CONFIGS")?,
            db_collection_results: get_env("MONGO_DB_COLLECTION_RESULTS")?,
            // pwd_key: get_env_b64_as_u8s("SERVICE_PWD_KEY")?,
            // token_key: get_env_b64_as_u8s("SERVICE_PWD_KEY")?,
            // token_duration_sec: get_env_parse("SERVICE_TOKEN_DURATION_SEC")?,
            // web_folder: get_env("SERVICE_WEB_FOLDER")?,
        })
    }

    pub fn database_connection_string(&self) -> Result<String> {
        let config = config();
        let connection_string = format!(
            "mongodb://{}:{}@{}/{}",
            config.db_user, config.db_password, config.db_url, config.db_name
        );
        Ok(connection_string)
    }
}

fn get_env(name: &'static str) -> Result<String> {
    env::var(name).map_err(|_| Error::ConfigMissingEnv(name))
}

fn get_env_b64_as_u8s(name: &'static str) -> Result<Vec<u8>> {
    base64_url::decode(&get_env(name)?).map_err(|_| Error::ConfigWrongFormat(name))
}

fn get_env_parse<T: FromStr>(name: &'static str) -> Result<T> {
    let value = get_env(name)?;
    value
        .parse::<T>()
        .map_err(|_| Error::ConfigWrongFormat(name))
}
