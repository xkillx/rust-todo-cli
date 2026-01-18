use todo::model::Task;
use todo::storage::Storage;

fn main() {
    println!("Testing JsonStorage...\n");

    // Create storage
    let storage = todo::storage::JsonStorage::new()
        .expect("Failed to create storage");

    println!("Storage path: {:?}", storage.path());
    println!("Storage exists: {}\n", storage.exists());

    // Load existing tasks
    let tasks = storage.load().expect("Failed to load tasks");

    println!("Current tasks: {}", tasks.len());

    if !tasks.is_empty() {
        println!("\nExisting tasks:");
        for task in &tasks {
            println!("  - {}", task);
        }
    }

    // Create a new test task
    let new_task = Task::new(
        "Test task from manual test".to_string(),
        Some("Created via test_storage binary".to_string()),
    );

    println!("\nNew task created:");
    println!("  ID: {}", new_task.id);
    println!("  Title: {}", new_task.title);

    // Save with new task
    let mut all_tasks = tasks.clone();
    all_tasks.push(new_task);

    storage.save(&all_tasks).expect("Failed to save tasks");

    println!("\n✓ Tasks saved successfully!");
    println!("\nTotal tasks in storage: {}", all_tasks.len());
}
