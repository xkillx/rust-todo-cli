//! Integration tests for service layer
//!
//! These tests verify the complete workflow from service to storage

use std::path::PathBuf;
use todo::service::TodoService;

/// Helper to create a temporary storage
fn temp_storage_path() -> PathBuf {
    std::env::temp_dir()
        .join("todo_service_integration")
        .join(uuid::Uuid::new_v4().to_string())
        .join("tasks.json")
}

fn create_service() -> TodoService<todo::storage::JsonStorage> {
    let path = temp_storage_path();
    let storage =
        todo::storage::JsonStorage::with_path(path).expect("Failed to create temp storage");

    TodoService::new(storage).expect("Failed to create service")
}

#[test]
fn test_integration_full_crud_workflow() {
    let service = create_service();

    // Create
    let task = service
        .add_task(
            "Integration test task".to_string(),
            Some("Testing full workflow".to_string()),
        )
        .expect("Failed to create task");

    assert_eq!(service.task_count(), 1);

    // Read
    let found = service.get_task(&task.id).expect("Task not found");
    assert_eq!(found.title, "Integration test task");

    // Update
    service
        .edit_task(&task.id, Some("Updated title".to_string()), None)
        .expect("Failed to update task");

    let updated = service.get_task(&task.id).expect("Task not found");
    assert_eq!(updated.title, "Updated title");

    // Delete
    service
        .delete_task(&task.id)
        .expect("Failed to delete task");
    assert_eq!(service.task_count(), 0);
}

#[test]
fn test_integration_multiple_tasks_workflow() {
    let service = create_service();

    // Add multiple tasks
    let task1 = service.add_task("Task 1".to_string(), None).unwrap();
    let task2 = service.add_task("Task 2".to_string(), None).unwrap();
    let _task3 = service.add_task("Task 3".to_string(), None).unwrap();

    // Complete some
    service.complete_task(&task2.id).unwrap();

    // Verify pending count
    let pending = service.list_pending_tasks();
    assert_eq!(pending.len(), 2);

    // Verify completed count
    let completed = service.list_completed_tasks();
    assert_eq!(completed.len(), 1);

    // Delete one
    service.delete_task(&task1.id).unwrap();

    // Verify counts
    assert_eq!(service.list_pending_tasks().len(), 1);
    assert_eq!(service.list_completed_tasks().len(), 1);
}

#[test]
fn test_integration_task_completion_workflow() {
    let service = create_service();

    let task = service
        .add_task("Multi-state task".to_string(), None)
        .unwrap();

    // Start as pending
    assert!(task.is_pending());
    assert_eq!(service.list_pending_tasks().len(), 1);
    assert_eq!(service.list_completed_tasks().len(), 0);

    // Complete it
    service.complete_task(&task.id).unwrap();
    let after_complete = service.get_task(&task.id).unwrap();
    assert!(after_complete.is_completed());
    assert_eq!(service.list_pending_tasks().len(), 0);
    assert_eq!(service.list_completed_tasks().len(), 1);

    // Uncomplete it
    service.uncomplete_task(&task.id).unwrap();
    let after_uncomplete = service.get_task(&task.id).unwrap();
    assert!(after_uncomplete.is_pending());
    assert_eq!(service.list_pending_tasks().len(), 1);
    assert_eq!(service.list_completed_tasks().len(), 0);
}

#[test]
fn test_integration_edit_workflow() {
    let service = create_service();

    let task = service
        .add_task(
            "Original".to_string(),
            Some("Original description".to_string()),
        )
        .unwrap();

    // Update title only
    service
        .edit_task(&task.id, Some("New title".to_string()), None)
        .unwrap();

    let t = service.get_task(&task.id).unwrap();
    assert_eq!(t.title, "New title");
    assert_eq!(t.description, Some("Original description".to_string()));

    // Update description only
    service
        .edit_task(&task.id, None, Some("New description".to_string()))
        .unwrap();

    let t = service.get_task(&task.id).unwrap();
    assert_eq!(t.title, "New title");
    assert_eq!(t.description, Some("New description".to_string()));

    // Clear description
    service
        .edit_task(&task.id, None, Some("".to_string()))
        .unwrap();

    let t = service.get_task(&task.id).unwrap();
    assert!(t.description.is_none());
}

#[test]
fn test_integration_unicode_support() {
    let service = create_service();

    let task = service
        .add_task(
            "Task with emoji 🎉 and 中文".to_string(),
            Some("Description with العربية و עברית".to_string()),
        )
        .unwrap();

    let found = service.get_task(&task.id).unwrap();
    assert_eq!(found.title, "Task with emoji 🎉 and 中文");
    assert_eq!(
        found.description,
        Some("Description with العربية و עברית".to_string())
    );
}

#[test]
fn test_integration_persistence_across_restarts() {
    let path = temp_storage_path();

    // Session 1: Create tasks
    {
        let storage =
            todo::storage::JsonStorage::with_path(path.clone()).expect("Failed to create storage");
        let service = TodoService::new(storage).expect("Failed to create service");

        service
            .add_task("Persistent task 1".to_string(), None)
            .unwrap();
        service
            .add_task("Persistent task 2".to_string(), None)
            .unwrap();
    }

    // Session 2: Load and modify
    {
        let storage =
            todo::storage::JsonStorage::with_path(path.clone()).expect("Failed to create storage");
        let service = TodoService::new(storage).expect("Failed to create service");

        assert_eq!(service.task_count(), 2);

        let tasks = service.list_tasks();
        service.complete_task(&tasks[0].id).unwrap();
    }

    // Session 3: Verify changes persisted
    {
        let storage =
            todo::storage::JsonStorage::with_path(path).expect("Failed to create storage");
        let service = TodoService::new(storage).expect("Failed to create service");

        assert_eq!(service.task_count(), 2);
        assert_eq!(service.list_completed_tasks().len(), 1);
        assert_eq!(service.list_pending_tasks().len(), 1);
    }
}

#[test]
fn test_integration_error_scenarios() {
    let service = create_service();

    // Try to complete non-existent task
    let result = service.complete_task("non-existent-id");
    assert!(result.is_err());

    // Try to delete non-existent task
    let result = service.delete_task("non-existent-id");
    assert!(result.is_err());

    // Try to edit non-existent task
    let result = service.edit_task("non-existent-id", Some("Title".to_string()), None);
    assert!(result.is_err());

    // Try to add empty title
    let result = service.add_task("   ".to_string(), None);
    assert!(result.is_err());

    // Try to add very long title
    let long_title = "a".repeat(300);
    let result = service.add_task(long_title, None);
    assert!(result.is_err());
}

#[test]
fn test_integration_large_dataset() {
    let service = create_service();

    // Add 100 tasks
    for i in 0..100 {
        service.add_task(format!("Task {}", i), None).unwrap();
    }

    assert_eq!(service.task_count(), 100);

    // Complete every other task
    let tasks = service.list_tasks();
    for (i, task) in tasks.iter().enumerate() {
        if i % 2 == 0 {
            service.complete_task(&task.id).unwrap();
        }
    }

    assert_eq!(service.list_completed_tasks().len(), 50);
    assert_eq!(service.list_pending_tasks().len(), 50);

    // Delete all completed tasks
    for task in service.list_completed_tasks() {
        service.delete_task(&task.id).unwrap();
    }

    assert_eq!(service.task_count(), 50);
}

#[test]
fn test_integration_concurrent_like_operations() {
    let service = create_service();

    let task1 = service.add_task("Task 1".to_string(), None).unwrap();
    let task2 = service.add_task("Task 2".to_string(), None).unwrap();
    let task3 = service.add_task("Task 3".to_string(), None).unwrap();

    // Perform multiple operations in sequence
    service.complete_task(&task1.id).unwrap();
    service.complete_task(&task2.id).unwrap();
    service
        .edit_task(&task3.id, Some("Updated Task 3".to_string()), None)
        .unwrap();
    service.delete_task(&task2.id).unwrap();

    // Verify final state
    assert_eq!(service.task_count(), 2);
    assert_eq!(service.list_completed_tasks().len(), 1);
    assert_eq!(service.list_pending_tasks().len(), 1);

    let remaining = service.list_tasks();
    assert!(remaining.iter().any(|t| t.id == task1.id));
    assert!(!remaining.iter().any(|t| t.id == task2.id));
    assert!(remaining.iter().any(|t| t.id == task3.id));

    let task3_updated = service.get_task(&task3.id).unwrap();
    assert_eq!(task3_updated.title, "Updated Task 3");
}
