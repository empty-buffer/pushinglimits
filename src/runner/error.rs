use derive_more::From;
use mongodb::error::Error as MongoError;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    ConfigNotFound,
    Database(String),
}

impl From<MongoError> for Error {
    fn from(error: MongoError) -> Self {
        Self::Database(error.to_string())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}
