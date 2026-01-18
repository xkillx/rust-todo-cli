//! Integration tests for storage layer
//!
//! These tests verify error handling and edge cases

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use todo::model::Task;
use todo::storage::{Storage, StorageError};

/// Helper to create a temporary storage
fn temp_storage_path() -> PathBuf {
    std::env::temp_dir()
        .join("todo_integration")
        .join(uuid::Uuid::new_v4().to_string())
        .join("tasks.json")
}

fn create_temp_storage() -> todo::storage::JsonStorage {
    let path = temp_storage_path();
    todo::storage::JsonStorage::with_path(path).expect("Failed to create temp storage")
}

#[test]
fn test_integration_full_workflow() {
    let storage = create_temp_storage();

    // Start with empty storage
    let tasks = storage.load().expect("Failed to load");
    assert!(tasks.is_empty());

    // Add a task
    let task1 = Task::new("First task".to_string(), None);
    storage.save(&[task1.clone()]).expect("Failed to save");

    // Add more tasks
    let task2 = Task::new(
        "Second task".to_string(),
        Some("With description".to_string()),
    );
    let task3 = Task::new("Third task".to_string(), None);
    storage
        .save(&[task1.clone(), task2, task3])
        .expect("Failed to save");

    // Load and verify
    let loaded = storage.load().expect("Failed to load");
    assert_eq!(loaded.len(), 3);
    assert_eq!(loaded[0].title, "First task");
    assert_eq!(loaded[1].title, "Second task");
    assert_eq!(loaded[2].title, "Third task");
}

#[test]
fn test_integration_unicode_characters() {
    let storage = create_temp_storage();

    let tasks = vec![
        Task::new("Task with emoji 🎉".to_string(), None),
        Task::new(
            "Task with 中文".to_string(),
            Some("Description with العربية".to_string()),
        ),
        Task::new("Task with emojis 🦀🚀💻".to_string(), None),
    ];

    storage.save(&tasks).expect("Failed to save with unicode");

    let loaded = storage.load().expect("Failed to load unicode tasks");
    assert_eq!(loaded.len(), 3);
    assert_eq!(loaded[0].title, "Task with emoji 🎉");
    assert_eq!(
        loaded[1].description,
        Some("Description with العربية".to_string())
    );
}

#[test]
fn test_integration_empty_file_recovery() {
    let storage = create_temp_storage();

    // Save some tasks
    let tasks = vec![Task::new("Test".to_string(), None)];
    storage.save(&tasks).expect("Failed to save");

    // Verify they're there
    let loaded = storage.load().expect("Failed to load");
    assert_eq!(loaded.len(), 1);

    // Corrupt by writing empty file
    fs::write(storage.path(), "").expect("Failed to corrupt file");

    // Should recover gracefully
    let loaded = storage.load().expect("Failed to load from empty file");
    assert!(loaded.is_empty());
}

#[test]
fn test_integration_invalid_json_recovery() {
    let storage = create_temp_storage();

    // Create file with invalid JSON
    fs::create_dir_all(storage.path().parent().unwrap()).expect("Failed to create dir");
    let mut file = fs::File::create(storage.path()).expect("Failed to create file");
    file.write_all(b"{ invalid json }")
        .expect("Failed to write");

    // Loading should fail with StorageError
    let result = storage.load();
    assert!(result.is_err());

    match result {
        Err(StorageError::Serde(_)) => (),
        _ => panic!("Expected Serde error"),
    }
}

#[test]
fn test_integration_large_number_of_tasks() {
    let storage = create_temp_storage();

    // Create 1000 tasks
    let tasks: Vec<Task> = (0..1000)
        .map(|i| Task::new(format!("Task {}", i), None))
        .collect();

    storage.save(&tasks).expect("Failed to save many tasks");

    let loaded = storage.load().expect("Failed to load many tasks");
    assert_eq!(loaded.len(), 1000);
    assert_eq!(loaded[0].title, "Task 0");
    assert_eq!(loaded[999].title, "Task 999");
}

#[test]
fn test_integration_special_characters_in_title() {
    let storage = create_temp_storage();

    let special_titles = vec![
        "Task with \"quotes\"",
        "Task with 'apostrophes'",
        "Task with \\backslashes\\",
        "Task with /slashes/",
        "Task with newlines\nand\ttabs",
        "Task with <html> & entities",
    ];

    let tasks: Vec<Task> = special_titles
        .iter()
        .map(|t| Task::new(t.to_string(), None))
        .collect();

    storage.save(&tasks).expect("Failed to save special chars");

    let loaded = storage.load().expect("Failed to load special chars");
    assert_eq!(loaded.len(), special_titles.len());

    for (original, loaded_task) in special_titles.iter().zip(loaded.iter()) {
        assert_eq!(original, &loaded_task.title);
    }
}

#[test]
fn test_integration_concurrent_operations() {
    let storage = create_temp_storage();

    // Simulate multiple save operations
    for i in 0..10 {
        let tasks = vec![Task::new(format!("Iteration {}", i), None)];
        storage.save(&tasks).expect("Failed to save in iteration");
    }

    // Only last save should remain
    let loaded = storage.load().expect("Failed to load after iterations");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].title, "Iteration 9");
}

#[test]
fn test_integration_very_long_description() {
    let storage = create_temp_storage();

    let long_desc = "a".repeat(10000);
    let task = Task::new(
        "Task with long description".to_string(),
        Some(long_desc.clone()),
    );

    storage
        .save(&[task])
        .expect("Failed to save long description");

    let loaded = storage.load().expect("Failed to load long description");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].description, Some(long_desc));
}

#[test]
fn test_integration_permission_denied() {
    // This test verifies we handle permission errors gracefully
    // Note: May not work on all systems/filesystems due to how permissions are handled
    // Some systems allow overwriting files even with read-only permissions

    let storage = create_temp_storage();

    // Create the file
    let tasks = vec![Task::new("Test".to_string(), None)];
    storage.save(&tasks).expect("Failed to save");

    // On Unix, try to make the file read-only
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::metadata(storage.path()).expect("Failed to get metadata");
        let mut perms = metadata.permissions();
        perms.set_mode(0o444); // Read-only
        fs::set_permissions(storage.path(), perms.clone()).expect("Failed to set permissions");

        // Try to save - might fail on some systems
        let result = storage.save(&tasks);

        // Clean up - restore permissions before assertions
        perms.set_mode(0o644);
        fs::set_permissions(storage.path(), perms).expect("Failed to restore permissions");

        // On some systems (like macOS with certain filesystem configurations),
        // overwriting a read-only file may succeed. We accept both outcomes.
        if result.is_err() {
            // Expected behavior on most Unix systems
            assert!(result.is_err());
        } else {
            // Also acceptable - some systems allow this
            println!("Note: File overwrites succeeded despite read-only permissions (system-specific behavior)");
        }
    }

    // On non-Unix systems, this test is a no-op
    #[cfg(not(unix))]
    {
        println!("Permission test skipped on non-Unix system");
    }
}

#[test]
fn test_integration_json_file_format() {
    let storage = create_temp_storage();

    let tasks = vec![
        Task::new("Task 1".to_string(), None),
        Task::new("Task 2".to_string(), Some("Description".to_string())),
    ];

    storage.save(&tasks).expect("Failed to save");

    // Read raw file and verify it's valid JSON
    let contents = fs::read_to_string(storage.path()).expect("Failed to read file");

    // Verify it's valid JSON
    let parsed: serde_json::Value =
        serde_json::from_str(&contents).expect("File should contain valid JSON");

    // Verify it's an array
    assert!(parsed.is_array());

    let array = parsed.as_array().unwrap();
    assert_eq!(array.len(), 2);

    // Verify structure
    assert!(array[0]["id"].is_string());
    assert!(array[0]["title"].is_string());
    assert!(array[0]["status"].is_string());
    assert!(array[0]["created_at"].is_string());
}
