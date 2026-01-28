use todo::service::TodoService;

fn main() {
    println!("=== TodoService Manual Test ===\n");

    // Create service
    let storage = todo::storage::JsonStorage::new().expect("Failed to create storage");

    let service = TodoService::new(storage).expect("Failed to create service");

    println!("Service created");
    println!("Current tasks: {}\n", service.task_count());

    // Load existing tasks
    let existing = service.list_tasks();
    if !existing.is_empty() {
        println!("Existing tasks:");
        for task in &existing {
            println!("  {}", task);
        }
        println!();
    }

    // Add a new task
    println!("Adding new task...");
    let new_task = service
        .add_task(
            "Manual test task".to_string(),
            Some("Created via test_service binary".to_string()),
        )
        .expect("Failed to add task");

    println!("Task added:");
    println!("  ID: {}", new_task.id);
    println!("  Title: {}", new_task.title);
    println!("  Status: {}\n", new_task.status);

    // List all tasks
    println!("All tasks ({}):", service.task_count());
    for task in service.list_tasks() {
        println!("  {}", task);
    }
    println!();

    // Complete the task
    println!("Completing task...");
    service
        .complete_task(&new_task.id)
        .expect("Failed to complete task");
    println!("Task completed\n");

    // Show pending vs completed
    println!("Pending tasks: {}", service.list_pending_tasks().len());
    println!("Completed tasks: {}", service.list_completed_tasks().len());
    println!();

    // Edit the task
    println!("Editing task...");
    service
        .edit_task(
            &new_task.id,
            Some("Updated manual test task".to_string()),
            None,
        )
        .expect("Failed to edit task");

    let updated = service.get_task(&new_task.id).unwrap();
    println!("Task edited:");
    println!("  New title: {}\n", updated.title);

    println!("=== Test completed successfully ===");
}
