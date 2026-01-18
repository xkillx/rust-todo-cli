//! Storage module - contains persistence layer
//!
//! This module provides an abstraction over different storage backends
//! through the `Storage` trait, along with a JSON-based implementation.

mod json;

use crate::model::Task;
pub use json::JsonStorage;
use thiserror::Error;

/// Result type for storage operations
pub type Result<T> = std::result::Result<T, StorageError>;

/// Abstract storage trait for persisting tasks
///
/// This trait allows for different storage implementations (JSON, database, etc.)
/// while providing a consistent interface for the service layer.
///
/// # Examples
///
/// ```ignore
/// use todo::storage::{Storage, JsonStorage};
///
/// let storage = JsonStorage::new()?;
/// let tasks = storage.load()?;
/// storage.save(&tasks)?;
/// # Ok::<(), todo::storage::StorageError>(())
/// ```
pub trait Storage: Send + Sync {
    /// Saves all tasks to persistent storage
    ///
    /// This operation should be atomic - either all tasks are saved or none.
    ///
    /// # Arguments
    ///
    /// * `tasks` - Slice of tasks to persist
    ///
    /// # Errors
    ///
    /// Returns `StorageError` if the save operation fails
    fn save(&self, tasks: &[Task]) -> Result<()>;

    /// Loads all tasks from persistent storage
    ///
    /// Returns an empty Vec if no tasks exist yet.
    ///
    /// # Errors
    ///
    /// Returns `StorageError` if the load operation fails
    fn load(&self) -> Result<Vec<Task>>;
}

/// Errors that can occur during storage operations
#[derive(Error, Debug)]
pub enum StorageError {
    /// IO error from file operations
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization/deserialization error
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    /// Config directory not found or cannot be created
    #[error("Config directory not found")]
    ConfigDirNotFound,

    /// Home directory not found
    #[error("Home directory not found")]
    HomeDirNotFound,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_error_display() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let storage_err = StorageError::Io(io_err);

        assert!(storage_err.to_string().contains("IO error"));
        assert!(storage_err.to_string().contains("file not found"));
    }

    #[test]
    fn test_storage_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let storage_err: StorageError = io_err.into();

        matches!(storage_err, StorageError::Io(_));
    }

    #[test]
    fn test_storage_error_from_serde() {
        let serde_err = serde_json::from_str::<serde_json::Value>("invalid json").unwrap_err();
        let storage_err: StorageError = serde_err.into();

        matches!(storage_err, StorageError::Serde(_));
    }
}
