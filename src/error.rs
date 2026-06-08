use crate::config::error::Error as ConfigError;
use crate::meter::error::Error as MeterError;
use crate::runner::error::Error as RunnerError;

use derive_more::From;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, From)]
pub enum Error {
    Generic(String),
    EmptyTestConfiguration,

    #[from]
    Config(ConfigError),
    #[from]
    Runner(RunnerError),
    #[from]
    Meter(MeterError),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}
