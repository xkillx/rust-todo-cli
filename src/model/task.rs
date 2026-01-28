use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a single task in the todo list
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Task {
    /// Unique identifier for the task (UUID v4)
    pub id: String,

    /// The title/name of the task (required)
    pub title: String,

    /// Optional detailed description
    pub description: Option<String>,

    /// Current status of the task
    pub status: TaskStatus,

    /// When the task was created
    pub created_at: DateTime<Utc>,

    /// Optional due date for the task
    pub due_date: Option<DateTime<Utc>>,
}

/// Represents the completion status of a task
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskStatus {
    /// Task is not yet completed
    Pending,
    /// Task has been completed
    Completed,
}

impl Task {
    /// Creates a new task with the given title and optional description
    ///
    /// # Arguments
    ///
    /// * `title` - The title of the task
    /// * `description` - An optional description
    ///
    /// # Examples
    ///
    /// ```
    /// use todo::model::Task;
    ///
    /// let task = Task::new("Buy groceries".to_string(), Some("Get milk and eggs".to_string()));
    /// ```
    pub fn new(title: String, description: Option<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            description,
            status: TaskStatus::Pending,
            created_at: Utc::now(),
            due_date: None,
        }
    }

    /// Marks the task as completed
    pub fn complete(&mut self) {
        self.status = TaskStatus::Completed;
    }

    /// Marks the task as pending (not completed)
    #[allow(dead_code)]
    pub fn uncomplete(&mut self) {
        self.status = TaskStatus::Pending;
    }

    /// Returns true if the task is completed
    pub fn is_completed(&self) -> bool {
        self.status == TaskStatus::Completed
    }

    /// Returns true if the task is pending
    pub fn is_pending(&self) -> bool {
        self.status == TaskStatus::Pending
    }
}

impl std::fmt::Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let status = if self.is_completed() { "✓" } else { " " };
        write!(
            f,
            "[{}] {} - {}",
            status,
            self.id.chars().take(8).collect::<String>(),
            self.title
        )
    }
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "Pending"),
            TaskStatus::Completed => write!(f, "Completed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_task() {
        let task = Task::new("Test task".to_string(), None);

        assert_eq!(task.title, "Test task");
        assert!(task.description.is_none());
        assert!(task.is_pending());
        assert!(!task.is_completed());
        assert!(!task.id.is_empty());
    }

    #[test]
    fn test_create_task_with_description() {
        let task = Task::new(
            "Test task".to_string(),
            Some("This is a description".to_string()),
        );

        assert_eq!(task.description, Some("This is a description".to_string()));
    }

    #[test]
    fn test_task_completion() {
        let mut task = Task::new("Test task".to_string(), None);

        assert!(task.is_pending());

        task.complete();
        assert!(task.is_completed());

        task.uncomplete();
        assert!(task.is_pending());
    }

    #[test]
    fn test_task_has_unique_id() {
        let task1 = Task::new("Task 1".to_string(), None);
        let task2 = Task::new("Task 2".to_string(), None);

        assert_ne!(task1.id, task2.id);
    }

    #[test]
    fn test_task_serialization() {
        let task = Task::new(
            "Buy groceries".to_string(),
            Some("Get milk and eggs".to_string()),
        );

        let serialized = serde_json::to_string(&task).unwrap();
        let deserialized: Task = serde_json::from_str(&serialized).unwrap();

        assert_eq!(task, deserialized);
    }

    #[test]
    fn test_task_serialization_json_format() {
        let task = Task::new("Test task".to_string(), None);

        let json = serde_json::to_string_pretty(&task).unwrap();

        // Verify JSON contains expected fields
        assert!(json.contains("\"id\""));
        assert!(json.contains("\"title\""));
        assert!(json.contains("\"Test task\""));
        assert!(json.contains("\"status\""));
        assert!(json.contains("\"Pending\""));
        assert!(json.contains("\"created_at\""));
    }

    #[test]
    fn test_task_with_due_date() {
        let mut task = Task::new("Task with deadline".to_string(), None);
        let due_date = Utc::now() + chrono::Duration::days(7);
        task.due_date = Some(due_date);

        assert!(task.due_date.is_some());
        assert_eq!(task.title, "Task with deadline");
    }

    #[test]
    fn test_task_display() {
        let task = Task::new("Buy groceries".to_string(), None);

        let display = format!("{}", task);

        assert!(display.contains("Buy groceries"));
        assert!(display.contains("]")); // Has status indicator
    }
}
