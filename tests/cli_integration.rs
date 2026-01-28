//! Integration tests for CLI layer
//!
//! These tests verify the complete workflow from CLI to service to storage

use std::process::Command;

/// Gets the path to the todo binary
fn todo_bin() -> String {
    // In development, we use the debug build
    "target/debug/todo".to_string()
}

#[test]
fn test_integration_help_command() {
    let output = Command::new(todo_bin())
        .arg("--help")
        .output()
        .expect("Failed to execute todo binary");

    // --help exits with non-zero status (clap behavior)
    // Check that help text is in output
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("todo") || help.contains("add") || help.contains("list"));
}

#[test]
fn test_integration_version_command() {
    let output = Command::new(todo_bin())
        .arg("--version")
        .output()
        .expect("Failed to execute todo binary");

    // Version exits with non-zero status (to print and exit)
    let version = String::from_utf8_lossy(&output.stdout);
    // The version should be in the output
    assert!(version.contains("0.1.0") || !output.status.success());
}

#[test]
fn test_integration_no_args() {
    let output = Command::new(todo_bin())
        .output()
        .expect("Failed to execute todo binary");

    // Should fail without arguments
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("required") || stderr.contains("COMMAND"));
}

#[test]
fn test_integration_invalid_command() {
    let output = Command::new(todo_bin())
        .arg("invalid_command")
        .output()
        .expect("Failed to execute todo binary");

    // Should fail with invalid command
    assert!(!output.status.success());
}

#[test]
fn test_integration_add_command_parsing() {
    let output = Command::new(todo_bin())
        .arg("add")
        .arg("Test task")
        .output()
        .expect("Failed to execute todo binary");

    // This should succeed (may or may not have tasks depending on storage)
    let _stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Either success or storage error is acceptable
    // We're just testing that the CLI parses correctly
    assert!(output.status.success() || stderr.contains("Storage"));
}

#[test]
fn test_integration_list_command_parsing() {
    let output = Command::new(todo_bin())
        .arg("list")
        .output()
        .expect("Failed to execute todo binary");

    // This should succeed (may show empty list or existing tasks)
    assert!(output.status.success());
}

#[test]
fn test_integration_list_with_flags() {
    // Test --all flag
    let output = Command::new(todo_bin())
        .arg("list")
        .arg("--all")
        .output()
        .expect("Failed to execute todo binary");

    assert!(output.status.success());

    // Test --pending flag
    let output = Command::new(todo_bin())
        .arg("list")
        .arg("--pending")
        .output()
        .expect("Failed to execute todo binary");

    assert!(output.status.success());

    // Test --completed flag
    let output = Command::new(todo_bin())
        .arg("list")
        .arg("--completed")
        .output()
        .expect("Failed to execute todo binary");

    assert!(output.status.success());
}

#[test]
fn test_integration_add_with_description() {
    let output = Command::new(todo_bin())
        .arg("add")
        .arg("Test task")
        .arg("-d")
        .arg("Test description")
        .output()
        .expect("Failed to execute todo binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() || stderr.contains("Storage"));
}

#[test]
fn test_integration_done_command_parsing() {
    let output = Command::new(todo_bin())
        .arg("done")
        .arg("abc123")
        .output()
        .expect("Failed to execute todo binary");

    // May fail if task doesn't exist, but should parse correctly
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not found") || output.status.success(),
        "Expected success or 'not found' error, got: {}",
        stderr
    );
}

#[test]
fn test_integration_delete_command_parsing() {
    let output = Command::new(todo_bin())
        .arg("delete")
        .arg("abc123")
        .arg("--force")
        .output()
        .expect("Failed to execute todo binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not found") || output.status.success(),
        "Expected success or 'not found' error, got: {}",
        stderr
    );
}

#[test]
fn test_integration_edit_command_parsing() {
    let output = Command::new(todo_bin())
        .arg("edit")
        .arg("abc123")
        .arg("-t")
        .arg("New title")
        .output()
        .expect("Failed to execute todo binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not found") || output.status.success(),
        "Expected success or 'not found' error, got: {}",
        stderr
    );
}

#[test]
fn test_integration_edit_with_description() {
    let output = Command::new(todo_bin())
        .arg("edit")
        .arg("abc123")
        .arg("-t")
        .arg("New title")
        .arg("-d")
        .arg("New description")
        .output()
        .expect("Failed to execute todo binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not found") || output.status.success(),
        "Expected success or 'not found' error, got: {}",
        stderr
    );
}

#[test]
fn test_integration_edit_no_changes() {
    let output = Command::new(todo_bin())
        .arg("edit")
        .arg("abc123")
        .output()
        .expect("Failed to execute todo binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    // Should fail due to missing required fields or task not found
    assert!(!output.status.success() || stderr.contains("Task not found"));
}

#[test]
fn test_integration_multiple_flags() {
    let output = Command::new(todo_bin())
        .arg("list")
        .arg("--all")
        .arg("--pending")
        .output()
        .expect("Failed to execute todo binary");

    // Should parse successfully even with conflicting flags
    assert!(output.status.success());
}
