use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Unsupported vendor: {0}")]
    UnsupportedVendor(String),

    #[error("Failed to connect to database: {0}")]
    ConnectionFailed(#[from] sqlx::Error),

    #[error("Invalid config: {0}")]
    InvalidConfig(String),
}