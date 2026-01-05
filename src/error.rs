//! Error types for jumprs

use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur when working with jump databases
#[derive(Error, Debug)]
pub enum Error {
    /// No database found during auto-detection
    #[error("no jump database found")]
    NoDatabaseFound,

    /// Database file not found at expected location
    #[error("database not found at {0}")]
    DatabaseNotFound(PathBuf),

    /// Failed to read database file
    #[error("failed to read database: {0}")]
    ReadError(#[from] std::io::Error),

    /// Failed to parse database entry
    #[error("failed to parse entry: {0}")]
    ParseError(String),

    /// Unsupported backend
    #[error("unsupported backend: {0}")]
    UnsupportedBackend(String),
}

/// Result type alias for jumprs operations
pub type Result<T> = std::result::Result<T, Error>;
