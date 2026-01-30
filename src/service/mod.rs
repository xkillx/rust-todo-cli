//! Service module - contains business logic layer
//!
//! This module provides the TodoService which implements all CRUD operations
//! for tasks, including validation and domain rules.

use crate::model::Task;
use crate::storage::{Storage, StorageError};
use std::sync::{Arc, RwLock};
use thiserror::Error;

/// Result type for service operations
pub type Result<T> = std::result::Result<T, ServiceError>;

/// Errors that can occur during service operations
#[derive(Error, Debug)]
pub enum ServiceError {
    /// Task not found with given ID
    #[error("Task not found: {0}")]
    TaskNotFound(String),

    /// Storage layer error
    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),

    /// Invalid task title
    #[error("Invalid task title: {0}")]
    InvalidTitle(String),

    /// No changes provided for update
    #[error("No changes provided: at least one field must be updated")]
    NoChanges,

    /// Task already has the requested status
    #[error("Task is already {0}")]
    AlreadyInRequestedStatus(String),
}

/// Todo service - manages tasks with business logic
///
/// The service maintains tasks in memory and persists changes to storage.
/// It uses RwLock for interior mutability, allowing multiple readers
/// or a single writer at a time.
///
/// # Examples
///
/// ```ignore
/// use todo::service::TodoService;
/// use todo::storage::JsonStorage;
///
/// let storage = JsonStorage::new()?;
/// let service = TodoService::new(storage)?;
/// # Ok::<(), todo::service::ServiceError>(())
/// ```
pub struct TodoService<S: Storage> {
    /// Persistent storage backend
    storage: Arc<S>,

    /// In-memory cache of tasks
    /// RwLock allows multiple concurrent readers or one writer
    tasks: RwLock<Vec<Task>>,
}

impl<S: Storage> TodoService<S> {
    /// Creates a new TodoService with the given storage backend
    ///
    /// # Arguments
    ///
    /// * `storage` - Storage implementation for persistence
    ///
    /// # Errors
    ///
    /// Returns `ServiceError::Storage` if loading initial tasks fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let storage = JsonStorage::new()?;
    /// let service = TodoService::new(storage)?;
    /// # Ok::<(), todo::service::ServiceError>(())
    /// ```
    pub fn new(storage: S) -> Result<Self> {
        // Load existing tasks from storage
        let tasks = storage.load().map_err(ServiceError::Storage)?;

        Ok(Self {
            storage: Arc::new(storage),
            tasks: RwLock::new(tasks),
        })
    }

    /// Returns the number of tasks
    #[allow(dead_code)]
    pub fn task_count(&self) -> usize {
        self.tasks.read().map(|tasks| tasks.len()).unwrap_or(0)
    }

    /// Adds a new task
    ///
    /// # Arguments
    ///
    /// * `title` - The task title (required)
    /// * `description` - Optional description
    ///
    /// # Returns
    ///
    /// Returns the created task with its generated ID
    ///
    /// # Errors
    ///
    /// - `InvalidTitle` if title is empty or too long
    /// - `Storage` if persistence fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let task = service.add_task(
    ///     "Buy groceries".to_string(),
    ///     Some("Get milk and eggs".to_string())
    /// )?;
    /// # Ok::<(), todo::service::ServiceError>(())
    /// ```
    pub fn add_task(&self, title: String, description: Option<String>) -> Result<Task> {
        // Validate title
        Self::validate_title(&title)?;

        // Create new task
        let task = Task::new(title, description);

        // Add to in-memory list
        {
            let mut tasks = self
                .tasks
                .write()
                .map_err(|_| ServiceError::Storage(StorageError::ConfigDirNotFound))?;

            tasks.push(task.clone());
        }

        // Persist to storage
        self.save_tasks()?;

        Ok(task)
    }

    /// Lists all tasks
    ///
    /// # Returns
    ///
    /// A vector of all tasks
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let all_tasks = service.list_tasks();
    /// ```
    pub fn list_tasks(&self) -> Vec<Task> {
        self.tasks
            .read()
            .map(|tasks| tasks.clone())
            .unwrap_or_default()
    }

    /// Lists only pending tasks
    ///
    /// # Returns
    ///
    /// A vector of pending tasks
    pub fn list_pending_tasks(&self) -> Vec<Task> {
        self.tasks
            .read()
            .map(|tasks| tasks.iter().filter(|t| t.is_pending()).cloned().collect())
            .unwrap_or_default()
    }

    /// Lists only completed tasks
    ///
    /// # Returns
    ///
    /// A vector of completed tasks
    pub fn list_completed_tasks(&self) -> Vec<Task> {
        self.tasks
            .read()
            .map(|tasks| tasks.iter().filter(|t| t.is_completed()).cloned().collect())
            .unwrap_or_default()
    }

    /// Gets a task by ID
    ///
    /// # Arguments
    ///
    /// * `id` - The task ID to search for
    ///
    /// # Returns
    ///
    /// `Some(task)` if found, `None` otherwise
    ///
    /// # Examples
    ///
    /// ```ignore
    /// if let Some(task) = service.get_task("task-id") {
    ///     println!("Found: {}", task.title);
    /// }
    /// ```
    pub fn get_task(&self, id: &str) -> Option<Task> {
        self.tasks
            .read()
            .ok()
            .and_then(|tasks| tasks.iter().find(|t| t.id == id).cloned())
    }

    /// Marks a task as completed
    ///
    /// # Arguments
    ///
    /// * `id` - The task ID to complete
    ///
    /// # Errors
    ///
    /// - `TaskNotFound` if no task exists with the given ID
    /// - `AlreadyInRequestedStatus` if task is already completed
    /// - `Storage` if persistence fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// service.complete_task("task-id")?;
    /// # Ok::<(), todo::service::ServiceError>(())
    /// ```
    pub fn complete_task(&self, id: &str) -> Result<()> {
        let mut tasks = self
            .tasks
            .write()
            .map_err(|_| ServiceError::Storage(StorageError::ConfigDirNotFound))?;

        let task = tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| ServiceError::TaskNotFound(id.to_string()))?;

        if task.is_completed() {
            return Err(ServiceError::AlreadyInRequestedStatus(
                "completed".to_string(),
            ));
        }

        task.complete();
        drop(tasks); // Release write lock before saving

        self.save_tasks()
    }

    /// Marks a task as pending (un-completes it)
    ///
    /// # Arguments
    ///
    /// * `id` - The task ID to mark as pending
    ///
    /// # Errors
    ///
    /// - `TaskNotFound` if no task exists with the given ID
    /// - `AlreadyInRequestedStatus` if task is already pending
    /// - `Storage` if persistence fails
    #[allow(dead_code)]
    pub fn uncomplete_task(&self, id: &str) -> Result<()> {
        let mut tasks = self
            .tasks
            .write()
            .map_err(|_| ServiceError::Storage(StorageError::ConfigDirNotFound))?;

        let task = tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| ServiceError::TaskNotFound(id.to_string()))?;

        if task.is_pending() {
            return Err(ServiceError::AlreadyInRequestedStatus(
                "pending".to_string(),
            ));
        }

        task.uncomplete();
        drop(tasks);

        self.save_tasks()
    }

    /// Edits a task
    ///
    /// # Arguments
    ///
    /// * `id` - The task ID to edit
    /// * `title` - Optional new title
    /// * `description` - Optional new description
    ///
    /// # Errors
    ///
    /// - `TaskNotFound` if no task exists with the given ID
    /// - `NoChanges` if both title and description are None
    /// - `InvalidTitle` if the new title is invalid
    /// - `Storage` if persistence fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// // Update just the title
    /// service.edit_task("task-id", Some("New title".to_string()), None)?;
    ///
    /// // Update just the description
    /// service.edit_task("task-id", None, Some("New description".to_string()))?;
    ///
    /// // Update both
    /// service.edit_task("task-id", Some("New title".to_string()), Some("New desc".to_string()))?;
    /// # Ok::<(), todo::service::ServiceError>(())
    /// ```
    pub fn edit_task(
        &self,
        id: &str,
        title: Option<String>,
        description: Option<String>,
    ) -> Result<()> {
        // Ensure at least one change is requested
        if title.is_none() && description.is_none() {
            return Err(ServiceError::NoChanges);
        }

        let mut tasks = self
            .tasks
            .write()
            .map_err(|_| ServiceError::Storage(StorageError::ConfigDirNotFound))?;

        let task = tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| ServiceError::TaskNotFound(id.to_string()))?;

        // Track if any actual changes were made
        let mut has_changes = false;

        // Update title if provided
        if let Some(new_title) = title {
            Self::validate_title(&new_title)?;
            if task.title != new_title {
                task.title = new_title;
                has_changes = true;
            }
        }

        // Update description if provided (None is valid - it clears the description)
        if let Some(new_desc) = description {
            let normalized_desc = if new_desc.trim().is_empty() {
                None
            } else {
                Some(new_desc)
            };

            if task.description != normalized_desc {
                task.description = normalized_desc;
                has_changes = true;
            }
        }

        // If no actual changes were made, return error
        if !has_changes {
            return Err(ServiceError::NoChanges);
        }

        drop(tasks);

        self.save_tasks()
    }

    /// Deletes a task
    ///
    /// # Arguments
    ///
    /// * `id` - The task ID to delete
    ///
    /// # Errors
    ///
    /// - `TaskNotFound` if no task exists with the given ID
    /// - `Storage` if persistence fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// service.delete_task("task-id")?;
    /// # Ok::<(), todo::service::ServiceError>(())
    /// ```
    pub fn delete_task(&self, id: &str) -> Result<()> {
        let mut tasks = self
            .tasks
            .write()
            .map_err(|_| ServiceError::Storage(StorageError::ConfigDirNotFound))?;

        let initial_len = tasks.len();

        tasks.retain(|t| t.id != id);

        if tasks.len() == initial_len {
            return Err(ServiceError::TaskNotFound(id.to_string()));
        }

        drop(tasks);

        self.save_tasks()
    }

    /// Validates a task title
    fn validate_title(title: &str) -> Result<()> {
        let trimmed = title.trim();

        if trimmed.is_empty() {
            return Err(ServiceError::InvalidTitle(
                "Title cannot be empty".to_string(),
            ));
        }

        if trimmed.len() > 200 {
            return Err(ServiceError::InvalidTitle(
                "Title cannot exceed 200 characters".to_string(),
            ));
        }

        Ok(())
    }

    /// Saves all tasks to storage
    fn save_tasks(&self) -> Result<()> {
        let tasks = self
            .tasks
            .read()
            .map_err(|_| ServiceError::Storage(StorageError::ConfigDirNotFound))?;

        self.storage.save(&tasks).map_err(ServiceError::Storage)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to create a service with temporary storage for testing
    fn create_test_service() -> TodoService<crate::storage::JsonStorage> {
        let temp_dir = std::env::temp_dir()
            .join("todo_service_test")
            .join(uuid::Uuid::new_v4().to_string());

        let storage_path = temp_dir.join("tasks.json");
        let storage = crate::storage::JsonStorage::with_path(storage_path)
            .expect("Failed to create test storage");

        TodoService::new(storage).expect("Failed to create test service")
    }

    #[test]
    fn test_service_error_display() {
        let err = ServiceError::TaskNotFound("123".to_string());
        assert!(err.to_string().contains("Task not found"));
        assert!(err.to_string().contains("123"));
    }

    #[test]
    fn test_service_error_from_storage() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let storage_err = StorageError::Io(io_err);
        let service_err: ServiceError = storage_err.into();

        assert!(matches!(service_err, ServiceError::Storage(_)));
    }

    #[test]
    fn test_service_error_invalid_title() {
        let err = ServiceError::InvalidTitle("Title cannot be empty".to_string());
        assert!(err.to_string().contains("Invalid task title"));
    }

    #[test]
    fn test_service_creation() {
        let service = create_test_service();
        assert_eq!(service.task_count(), 0);
    }

    #[test]
    fn test_add_task() {
        let service = create_test_service();

        let task = service
            .add_task("Test task".to_string(), None)
            .expect("Failed to add task");

        assert_eq!(task.title, "Test task");
        assert!(task.is_pending());
        assert_eq!(service.task_count(), 1);
    }

    #[test]
    fn test_add_task_with_description() {
        let service = create_test_service();

        let task = service
            .add_task("Test task".to_string(), Some("Description".to_string()))
            .expect("Failed to add task");

        assert_eq!(task.description, Some("Description".to_string()));
    }

    #[test]
    fn test_add_multiple_tasks() {
        let service = create_test_service();

        service.add_task("Task 1".to_string(), None).unwrap();
        service.add_task("Task 2".to_string(), None).unwrap();
        service.add_task("Task 3".to_string(), None).unwrap();

        assert_eq!(service.task_count(), 3);

        let tasks = service.list_tasks();
        assert_eq!(tasks.len(), 3);
    }

    #[test]
    fn test_add_empty_title() {
        let service = create_test_service();

        let result = service.add_task("   ".to_string(), None);

        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::InvalidTitle(_));
    }

    #[test]
    fn test_add_too_long_title() {
        let service = create_test_service();

        let long_title = "a".repeat(201);
        let result = service.add_task(long_title, None);

        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::InvalidTitle(_));
    }

    #[test]
    fn test_list_tasks() {
        let service = create_test_service();

        service.add_task("Task 1".to_string(), None).unwrap();
        service.add_task("Task 2".to_string(), None).unwrap();

        let tasks = service.list_tasks();
        assert_eq!(tasks.len(), 2);
    }

    #[test]
    fn test_get_task() {
        let service = create_test_service();

        let added = service.add_task("Test task".to_string(), None).unwrap();

        let found = service.get_task(&added.id);
        assert!(found.is_some());

        let task = found.unwrap();
        assert_eq!(task.id, added.id);
        assert_eq!(task.title, "Test task");
    }

    #[test]
    fn test_get_task_not_found() {
        let service = create_test_service();

        let found = service.get_task("non-existent-id");
        assert!(found.is_none());
    }

    #[test]
    fn test_complete_task() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();
        assert!(task.is_pending());

        service.complete_task(&task.id).unwrap();

        let found = service.get_task(&task.id).unwrap();
        assert!(found.is_completed());
    }

    #[test]
    fn test_complete_task_not_found() {
        let service = create_test_service();

        let result = service.complete_task("non-existent-id");
        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::TaskNotFound(_));
    }

    #[test]
    fn test_complete_task_already_completed() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();
        service.complete_task(&task.id).unwrap();

        let result = service.complete_task(&task.id);
        assert!(result.is_err());
        matches!(
            result.unwrap_err(),
            ServiceError::AlreadyInRequestedStatus(_)
        );
    }

    #[test]
    fn test_uncomplete_task() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();
        service.complete_task(&task.id).unwrap();

        service.uncomplete_task(&task.id).unwrap();

        let found = service.get_task(&task.id).unwrap();
        assert!(found.is_pending());
    }

    #[test]
    fn test_delete_task() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();
        assert_eq!(service.task_count(), 1);

        service.delete_task(&task.id).unwrap();

        assert_eq!(service.task_count(), 0);
        assert!(service.get_task(&task.id).is_none());
    }

    #[test]
    fn test_delete_task_not_found() {
        let service = create_test_service();

        let result = service.delete_task("non-existent-id");
        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::TaskNotFound(_));
    }

    #[test]
    fn test_edit_task_title() {
        let service = create_test_service();

        let task = service
            .add_task("Original title".to_string(), None)
            .unwrap();

        service
            .edit_task(&task.id, Some("Updated title".to_string()), None)
            .unwrap();

        let found = service.get_task(&task.id).unwrap();
        assert_eq!(found.title, "Updated title");
    }

    #[test]
    fn test_edit_task_description() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();

        service
            .edit_task(&task.id, None, Some("New description".to_string()))
            .unwrap();

        let found = service.get_task(&task.id).unwrap();
        assert_eq!(found.description, Some("New description".to_string()));
    }

    #[test]
    fn test_edit_task_both_fields() {
        let service = create_test_service();

        let task = service
            .add_task(
                "Original title".to_string(),
                Some("Original description".to_string()),
            )
            .unwrap();

        service
            .edit_task(
                &task.id,
                Some("New title".to_string()),
                Some("New description".to_string()),
            )
            .unwrap();

        let found = service.get_task(&task.id).unwrap();
        assert_eq!(found.title, "New title");
        assert_eq!(found.description, Some("New description".to_string()));
    }

    #[test]
    fn test_edit_task_no_changes() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();

        let result = service.edit_task(&task.id, None, None);
        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::NoChanges);
    }

    #[test]
    fn test_edit_task_not_found() {
        let service = create_test_service();

        let result = service.edit_task("non-existent-id", Some("New title".to_string()), None);
        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::TaskNotFound(_));
    }

    #[test]
    fn test_edit_task_invalid_title() {
        let service = create_test_service();

        let task = service.add_task("Test task".to_string(), None).unwrap();

        let result = service.edit_task(&task.id, Some("   ".to_string()), None);
        assert!(result.is_err());
        matches!(result.unwrap_err(), ServiceError::InvalidTitle(_));
    }

    #[test]
    fn test_list_pending_tasks() {
        let service = create_test_service();

        let _task1 = service.add_task("Task 1".to_string(), None).unwrap();
        let task2 = service.add_task("Task 2".to_string(), None).unwrap();
        let _task3 = service.add_task("Task 3".to_string(), None).unwrap();

        service.complete_task(&task2.id).unwrap();

        let pending = service.list_pending_tasks();
        assert_eq!(pending.len(), 2);
        assert!(!pending.iter().any(|t| t.id == task2.id));
    }

    #[test]
    fn test_list_completed_tasks() {
        let service = create_test_service();

        let task1 = service.add_task("Task 1".to_string(), None).unwrap();
        let _task2 = service.add_task("Task 2".to_string(), None).unwrap();

        service.complete_task(&task1.id).unwrap();

        let completed = service.list_completed_tasks();
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].id, task1.id);
    }

    #[test]
    fn test_clears_empty_description() {
        let service = create_test_service();

        let task = service
            .add_task("Test task".to_string(), Some("Description".to_string()))
            .unwrap();

        service
            .edit_task(&task.id, None, Some("   ".to_string()))
            .unwrap();

        let found = service.get_task(&task.id).unwrap();
        assert!(found.description.is_none());
    }

    #[test]
    fn test_service_persistence() {
        let temp_dir = std::env::temp_dir()
            .join("todo_service_persistence_test")
            .join(uuid::Uuid::new_v4().to_string());

        let storage_path = temp_dir.join("tasks.json");

        // Create service and add task
        {
            let storage = crate::storage::JsonStorage::with_path(storage_path.clone())
                .expect("Failed to create storage");
            let service = TodoService::new(storage).expect("Failed to create service");

            service
                .add_task("Persistent task".to_string(), None)
                .unwrap();
        }

        // Create new service instance - should load the task
        {
            let storage = crate::storage::JsonStorage::with_path(storage_path)
                .expect("Failed to create storage");
            let service = TodoService::new(storage).expect("Failed to create service");

            assert_eq!(service.task_count(), 1);

            let tasks = service.list_tasks();
            assert_eq!(tasks[0].title, "Persistent task");
        }
    }

    // ========== Edge Case Tests ==========

    #[test]
    fn test_service_add_empty_title() {
        let service = create_test_service();
        let result = service.add_task("".to_string(), None);
        assert!(matches!(result, Err(ServiceError::InvalidTitle(_))));
    }

    #[test]
    fn test_service_add_whitespace_only_title() {
        let service = create_test_service();
        let result = service.add_task("   \t\n   ".to_string(), None);
        assert!(matches!(result, Err(ServiceError::InvalidTitle(_))));
    }

    #[test]
    fn test_service_add_very_long_title() {
        let service = create_test_service();
        // Create a title that exceeds the 200 character limit
        let long_title = "a".repeat(201);
        let result = service.add_task(long_title, None);
        assert!(matches!(result, Err(ServiceError::InvalidTitle(_))));
    }

    #[test]
    fn test_service_add_title_at_limit() {
        let service = create_test_service();
        // Title exactly at the 200 character limit should work
        let title = "a".repeat(200);
        let result = service.add_task(title, None);
        assert!(result.is_ok());
    }

    #[test]
    fn test_service_unicode_in_title_and_description() {
        let service = create_test_service();

        // Test various unicode characters
        let unicode_titles = vec![
            "日本語のタスク",                  // Japanese
            "Задача на русском",               // Russian
            "任务 中文",                       // Chinese
            "Tâche avec accents",              // French
            "🎉🎊 Celebration! 🎉",            // Emojis
            "Mix of的正常text with émojis 🚀", // Mixed
        ];

        for title in unicode_titles {
            let result = service.add_task(title.to_string(), None);
            assert!(result.is_ok(), "Failed to add task with title: {}", title);

            let tasks = service.list_tasks();
            assert!(!tasks.is_empty());
            assert_eq!(tasks.last().unwrap().title, title);
        }
    }

    #[test]
    fn test_service_special_characters_in_description() {
        let service = create_test_service();

        let special_descriptions = vec![
            "Line 1\nLine 2\nLine 3",          // Newlines
            "Tab\there",                       // Tabs
            "Quote \"test\" and 'apostrophe'", // Quotes
            "Backslash \\ test",               // Backslashes
            "JSON: {\"key\": \"value\"}",      // JSON-like content
            "<xml>tag</xml>",                  // XML-like content
        ];

        for desc in special_descriptions {
            let result = service.add_task("Test task".to_string(), Some(desc.to_string()));
            assert!(result.is_ok());

            let tasks = service.list_tasks();
            assert_eq!(tasks.last().unwrap().description, Some(desc.to_string()));
        }
    }

    #[test]
    fn test_service_complete_nonexistent_task() {
        let service = create_test_service();
        let fake_id = uuid::Uuid::new_v4().to_string();
        let result = service.complete_task(&fake_id);
        assert!(matches!(result, Err(ServiceError::TaskNotFound(_))));
    }

    #[test]
    fn test_service_delete_nonexistent_task() {
        let service = create_test_service();
        let fake_id = uuid::Uuid::new_v4().to_string();
        let result = service.delete_task(&fake_id);
        assert!(matches!(result, Err(ServiceError::TaskNotFound(_))));
    }

    #[test]
    fn test_service_edit_task_no_changes() {
        let service = create_test_service();
        let task = service
            .add_task("Original title".to_string(), None)
            .unwrap();
        let result = service.edit_task(&task.id, None, None);
        assert!(matches!(result, Err(ServiceError::NoChanges)));
    }

    #[test]
    fn test_service_edit_task_same_values() {
        let service = create_test_service();
        let task = service
            .add_task(
                "Original title".to_string(),
                Some("Description".to_string()),
            )
            .unwrap();
        let result = service.edit_task(
            &task.id,
            Some("Original title".to_string()),
            Some("Description".to_string()),
        );
        assert!(matches!(result, Err(ServiceError::NoChanges)));
    }

    #[test]
    fn test_service_clear_description() {
        let service = create_test_service();
        let task = service
            .add_task("Task".to_string(), Some("Description".to_string()))
            .unwrap();
        assert!(task.description.is_some());

        service
            .edit_task(&task.id, None, Some("".to_string()))
            .unwrap();

        let updated = service.get_task(&task.id).unwrap();
        assert_eq!(updated.description, None);
    }

    #[test]
    fn test_service_edit_nonexistent_task() {
        let service = create_test_service();
        let fake_id = uuid::Uuid::new_v4().to_string();
        let result = service.edit_task(&fake_id, Some("New title".to_string()), None);
        assert!(matches!(result, Err(ServiceError::TaskNotFound(_))));
    }

    #[test]
    fn test_service_list_empty() {
        let service = create_test_service();
        assert!(service.list_tasks().is_empty());
        assert!(service.list_pending_tasks().is_empty());
        assert!(service.list_completed_tasks().is_empty());
    }

    #[test]
    fn test_service_unicode_error_messages() {
        let service = create_test_service();
        let result = service.complete_task("日本語ID");
        assert!(result.is_err());
        let error_msg = result.unwrap_err().to_string();
        assert!(error_msg.contains("Task not found") || error_msg.contains("日本語ID"));
    }
}
