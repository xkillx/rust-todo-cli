//! JSON-based storage implementation
//!
//! Stores tasks as a JSON file in the user's home directory:
//! `~/.todo/tasks.json`

use crate::model::Task;
use crate::storage::{Result, Storage, StorageError};
use std::fs;
use std::path::PathBuf;

/// JSON file-based storage implementation
///
/// Tasks are stored in `~/.todo/tasks.json` as a JSON array.
/// The file and directory are created automatically if they don't exist.
///
/// # Examples
///
/// ```ignore
/// use todo::storage::{Storage, JsonStorage};
///
/// let storage = JsonStorage::new()?;
/// storage.save(&tasks)?;
/// let tasks = storage.load()?;
/// # Ok::<(), todo::storage::StorageError>(())
/// ```
#[derive(Debug, Clone)]
pub struct JsonStorage {
    /// Path to the tasks.json file
    file_path: PathBuf,
}

impl JsonStorage {
    /// Creates a new JsonStorage with default path
    ///
    /// The default location is `~/.todo/tasks.json`
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use todo::storage::JsonStorage;
    ///
    /// let storage = JsonStorage::new()?;
    /// # Ok::<(), todo::storage::StorageError>(())
    /// ```
    pub fn new() -> Result<Self> {
        Self::with_path(Self::default_path()?)
    }

    /// Creates a new JsonStorage with a custom file path
    ///
    /// Useful for testing or alternative storage locations
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the JSON file
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use std::path::PathBuf;
    /// use todo::storage::JsonStorage;
    ///
    /// let storage = JsonStorage::with_path(PathBuf::from("/tmp/custom_tasks.json"))?;
    /// # Ok::<(), todo::storage::StorageError>(())
    /// ```
    pub fn with_path(path: PathBuf) -> Result<Self> {
        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).map_err(|_| StorageError::ConfigDirNotFound)?;
            }
        }

        Ok(Self { file_path: path })
    }

    /// Returns the default storage path
    ///
    /// Platform-specific:
    /// - Unix/Linux/macOS: `~/.todo/tasks.json`
    /// - Windows: Would use `%APPDATA%` in production
    fn default_path() -> Result<PathBuf> {
        let home = dirs::home_dir().ok_or(StorageError::HomeDirNotFound)?;

        Ok(home.join(".todo").join("tasks.json"))
    }

    /// Returns the current file path
    #[allow(dead_code)]
    pub fn path(&self) -> &PathBuf {
        &self.file_path
    }

    /// Checks if the storage file exists
    pub fn exists(&self) -> bool {
        self.file_path.exists()
    }
}

impl Default for JsonStorage {
    fn default() -> Self {
        Self::new().expect("Failed to create default JsonStorage")
    }
}

impl Storage for JsonStorage {
    /// Saves tasks to the JSON file
    ///
    /// This creates a temporary file and atomically moves it to prevent
    /// data corruption if the write is interrupted.
    ///
    /// # Arguments
    ///
    /// * `tasks` - Slice of tasks to save
    fn save(&self, tasks: &[Task]) -> Result<()> {
        // Serialize tasks to JSON
        let json = serde_json::to_string_pretty(tasks)?;

        // Create temporary file for atomic write
        let temp_path = self.file_path.with_extension("tmp");
        fs::write(&temp_path, json)?;

        // Atomically move temp file to actual location
        fs::rename(&temp_path, &self.file_path)?;

        Ok(())
    }

    /// Loads tasks from the JSON file
    ///
    /// Returns an empty Vec if:
    /// - The file doesn't exist yet
    /// - The file is empty
    ///
    /// # Errors
    ///
    /// Returns `StorageError` if:
    /// - The file exists but cannot be read
    /// - The file contains invalid JSON
    fn load(&self) -> Result<Vec<Task>> {
        // Return empty Vec if file doesn't exist
        if !self.exists() {
            return Ok(Vec::new());
        }

        // Read file contents
        let contents = fs::read_to_string(&self.file_path)?;

        // Return empty Vec if file is empty
        if contents.trim().is_empty() {
            return Ok(Vec::new());
        }

        // Deserialize JSON to Vec<Task>
        let tasks = serde_json::from_str(&contents)?;

        Ok(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to create a temporary storage for testing
    fn create_temp_storage() -> JsonStorage {
        let temp_dir = std::env::temp_dir()
            .join("todo_test")
            .join(uuid::Uuid::new_v4().to_string());

        // Clean up any existing test directory
        if temp_dir.exists() {
            fs::remove_dir_all(&temp_dir).ok();
        }

        let file_path = temp_dir.join("tasks.json");
        JsonStorage::with_path(file_path).expect("Failed to create temp storage")
    }

    #[test]
    fn test_json_storage_creation() {
        let storage = create_temp_storage();
        assert!(!storage.exists());
    }

    #[test]
    fn test_json_storage_save_and_load() {
        let storage = create_temp_storage();

        // Create test tasks
        let tasks = vec![
            Task::new("Task 1".to_string(), None),
            Task::new("Task 2".to_string(), Some("Description".to_string())),
        ];

        // Save tasks
        storage.save(&tasks).expect("Failed to save tasks");

        // Verify file exists
        assert!(storage.exists());

        // Load tasks
        let loaded = storage.load().expect("Failed to load tasks");

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].title, "Task 1");
        assert_eq!(loaded[1].title, "Task 2");
        assert_eq!(loaded[1].description, Some("Description".to_string()));
    }

    #[test]
    fn test_json_storage_load_empty_file() {
        let storage = create_temp_storage();

        // Load should return empty Vec when file doesn't exist
        let loaded = storage.load().expect("Failed to load");
        assert!(loaded.is_empty());

        // Save empty Vec
        storage.save(&[]).expect("Failed to save");

        // Load should still return empty Vec
        let loaded = storage.load().expect("Failed to load");
        assert!(loaded.is_empty());
    }

    #[test]
    fn test_json_storage_with_existing_directory() {
        let storage = create_temp_storage();

        // First save creates the directory
        let tasks = vec![Task::new("Test".to_string(), None)];
        storage.save(&tasks).expect("Failed to save");

        // Second save should work fine
        let tasks2 = vec![
            Task::new("Test 2".to_string(), None),
            Task::new("Test 3".to_string(), None),
        ];
        storage.save(&tasks2).expect("Failed to save");

        let loaded = storage.load().expect("Failed to load");
        assert_eq!(loaded.len(), 2);
    }

    #[test]
    fn test_json_storage_overwrites_existing_data() {
        let storage = create_temp_storage();

        // Save initial data
        let tasks1 = vec![Task::new("Original".to_string(), None)];
        storage.save(&tasks1).expect("Failed to save");

        // Save new data
        let tasks2 = vec![
            Task::new("New 1".to_string(), None),
            Task::new("New 2".to_string(), None),
        ];
        storage.save(&tasks2).expect("Failed to save");

        // Verify only new data exists
        let loaded = storage.load().expect("Failed to load");
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].title, "New 1");
        assert_eq!(loaded[1].title, "New 2");
    }

    #[test]
    fn test_json_storage_with_custom_path() {
        let custom_path = std::env::temp_dir()
            .join("todo_custom")
            .join(uuid::Uuid::new_v4().to_string())
            .join("custom_tasks.json");

        let storage = JsonStorage::with_path(custom_path.clone())
            .expect("Failed to create storage with custom path");

        assert_eq!(storage.path(), &custom_path);

        let tasks = vec![Task::new("Custom path task".to_string(), None)];
        storage.save(&tasks).expect("Failed to save");

        let loaded = storage.load().expect("Failed to load");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].title, "Custom path task");
    }

    #[test]
    fn test_json_storage_preserves_all_task_fields() {
        let storage = create_temp_storage();

        use chrono::{Duration, Utc};

        let mut task = Task::new(
            "Complex task".to_string(),
            Some("Detailed description".to_string()),
        );
        task.complete();
        task.due_date = Some(Utc::now() + Duration::days(7));

        let tasks = vec![task.clone()];
        storage.save(&tasks).expect("Failed to save");

        let loaded = storage.load().expect("Failed to load");
        assert_eq!(loaded.len(), 1);

        let loaded_task = &loaded[0];
        assert_eq!(loaded_task.title, task.title);
        assert_eq!(loaded_task.description, task.description);
        assert_eq!(loaded_task.status, task.status);
        assert_eq!(loaded_task.id, task.id);
        assert!(loaded_task.due_date.is_some());
    }

    #[test]
    fn test_json_storage_corrupted_json_recovery() {
        let temp_dir = std::env::temp_dir()
            .join("todo_test")
            .join(uuid::Uuid::new_v4().to_string());

        let file_path = temp_dir.join("tasks.json");
        fs::create_dir_all(&temp_dir).unwrap();

        // Write corrupted JSON
        fs::write(&file_path, "{invalid json content").unwrap();

        let storage = JsonStorage::with_path(file_path).unwrap();
        let result = storage.load();

        // Should handle corrupted data gracefully
        assert!(result.is_err());
    }

    #[test]
    fn test_json_storage_empty_file() {
        let temp_dir = std::env::temp_dir()
            .join("todo_test")
            .join(uuid::Uuid::new_v4().to_string());

        let file_path = temp_dir.join("tasks.json");
        fs::create_dir_all(&temp_dir).unwrap();

        // Create empty file
        fs::write(&file_path, "").unwrap();

        let storage = JsonStorage::with_path(file_path).unwrap();
        let tasks = storage.load().unwrap();

        assert!(tasks.is_empty());
    }

    #[test]
    fn test_json_storage_whitespace_only_file() {
        let temp_dir = std::env::temp_dir()
            .join("todo_test")
            .join(uuid::Uuid::new_v4().to_string());

        let file_path = temp_dir.join("tasks.json");
        fs::create_dir_all(&temp_dir).unwrap();

        // Create file with only whitespace
        fs::write(&file_path, "   \n\t  \n  ").unwrap();

        let storage = JsonStorage::with_path(file_path).unwrap();
        let tasks = storage.load().unwrap();

        assert!(tasks.is_empty());
    }

    #[test]
    fn test_json_storage_atomic_write() {
        let storage = create_temp_storage();

        // Create tasks
        let task1 = Task::new("Task 1".to_string(), None);
        let task2 = Task::new("Task 2".to_string(), None);

        // Save tasks
        storage.save(&vec![task1.clone(), task2.clone()]).unwrap();

        // Verify file is valid JSON
        let content = fs::read_to_string(&storage.file_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&content).unwrap();

        assert!(parsed.is_array());
        assert_eq!(parsed.as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_json_storage_invalid_json_array() {
        let temp_dir = std::env::temp_dir()
            .join("todo_test")
            .join(uuid::Uuid::new_v4().to_string());

        let file_path = temp_dir.join("tasks.json");
        fs::create_dir_all(&temp_dir).unwrap();

        // Write invalid JSON (valid JSON but not an array)
        fs::write(&file_path, r#"{"key": "value"}"#).unwrap();

        let storage = JsonStorage::with_path(file_path).unwrap();
        let result = storage.load();

        // Should fail - we expect an array
        assert!(result.is_err());
    }

    #[test]
    fn test_json_storage_partial_json() {
        let temp_dir = std::env::temp_dir()
            .join("todo_test")
            .join(uuid::Uuid::new_v4().to_string());

        let file_path = temp_dir.join("tasks.json");
        fs::create_dir_all(&temp_dir).unwrap();

        // Write partial JSON (incomplete array)
        fs::write(&file_path, r#"["#).unwrap();

        let storage = JsonStorage::with_path(file_path).unwrap();
        let result = storage.load();

        // Should fail
        assert!(result.is_err());
    }
}
