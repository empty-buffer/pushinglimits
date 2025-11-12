use std::io;

pub type Result<T> = core::result::Result<T, Error>;

use derive_more::From;
use serde_json;

#[derive(Debug, From)]
pub enum Error {
    #[from]
    IO(io::Error),

    #[from]
    JSON(serde_json::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

// impl From<MongoError> for Error {
//     fn from(error: MongoError) -> Self {
//         Self::Database(error.to_string())
//     }
// }
