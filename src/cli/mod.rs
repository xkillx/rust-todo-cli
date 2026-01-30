//! CLI module - contains command-line interface code
//!
//! This module defines the command structure using clap for argument parsing,
//! and provides handlers for each command that interact with the TodoService.

use crate::service::{ServiceError, TodoService};
use clap::{Parser, Subcommand};
use colored::Colorize;

/// Todo CLI - A fast, ergonomic task manager
///
/// A simple command-line tool for managing tasks with local JSON storage.
#[derive(Parser, Debug)]
#[command(name = "todo")]
#[command(author = "Your Name <you@example.com>")]
#[command(version = "0.1.0")]
#[command(about = "A fast, ergonomic CLI task manager", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Available todo commands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Add a new task
    ///
    /// Creates a new task with the given title and optional description.
    /// The task will be assigned a unique ID and set to pending status.
    Add {
        /// Task title (required)
        ///
        /// The title should be descriptive but concise (max 200 characters).
        /// Wrap in quotes if it contains spaces: "Buy groceries"
        title: String,

        /// Task description (optional)
        ///
        /// Additional details about the task. Use -d or --description followed by the text.
        #[arg(short, long)]
        description: Option<String>,
    },

    /// List tasks
    ///
    /// Display all tasks, optionally filtered by status.
    /// Tasks are shown with their ID, status, title, and creation date.
    List {
        /// Show all tasks, including completed ones
        ///
        /// By default, only pending tasks are shown. Use --all to see completed tasks too.
        #[arg(short, long)]
        all: bool,

        /// Show only pending tasks (default behavior)
        #[arg(short, long)]
        pending: bool,

        /// Show only completed tasks
        #[arg(short, long)]
        completed: bool,
    },

    /// Mark a task as completed
    ///
    /// Changes the status of a task from pending to completed.
    Done {
        /// Task ID to mark as completed
        ///
        /// Use the short ID (first 8 characters) shown in the list.
        /// If the task is already completed, you'll get a warning.
        id: String,
    },

    /// Delete a task
    ///
    /// Permanently removes a task from the list.
    /// This action cannot be undone.
    Delete {
        /// Task ID to delete
        ///
        /// Use the short ID shown in the list.
        /// You'll be asked to confirm unless --force is used.
        id: String,

        /// Skip confirmation prompt
        ///
        /// Delete immediately without asking for confirmation.
        #[arg(short, long)]
        force: bool,
    },

    /// Edit a task
    ///
    /// Update the title and/or description of an existing task.
    /// At least one field must be specified.
    Edit {
        /// Task ID to edit
        ///
        /// Use the short ID shown in the list.
        id: String,

        /// New title for the task
        ///
        /// Use -t or --title followed by the new title.
        #[arg(short, long)]
        title: Option<String>,

        /// New description for the task
        ///
        /// Use -d or --description followed by the new description.
        /// Use empty string "" to clear the description.
        #[arg(short, long)]
        description: Option<String>,
    },
}

impl Cli {
    /// Runs the CLI application
    ///
    /// This is the main entry point that handles command execution.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Storage initialization fails
    /// - Command execution fails
    pub fn run(&self) -> Result<(), CliError> {
        // Create storage
        let storage = crate::storage::JsonStorage::new().map_err(CliError::Storage)?;

        // Create service
        let service = TodoService::new(storage).map_err(CliError::Service)?;

        // Execute command
        match &self.command {
            Commands::Add { title, description } => self.cmd_add(&service, title, description),
            Commands::List {
                all,
                pending,
                completed,
            } => self.cmd_list(&service, *all, *pending, *completed),
            Commands::Done { id } => self.cmd_done(&service, id),
            Commands::Delete { id, force } => self.cmd_delete(&service, id, *force),
            Commands::Edit {
                id,
                title,
                description,
            } => self.cmd_edit(&service, id, title, description),
        }
    }

    /// Handler for the `add` command
    fn cmd_add(
        &self,
        service: &TodoService<crate::storage::JsonStorage>,
        title: &str,
        description: &Option<String>,
    ) -> Result<(), CliError> {
        let task = service
            .add_task(title.to_string(), description.clone())
            .map_err(CliError::Service)?;

        println!("{}", "✓ Task added:".green().bold());
        println!(
            "  ID: {}",
            task.id.chars().take(8).collect::<String>().cyan()
        );
        println!("  Title: {}", task.title.white());

        if let Some(desc) = &task.description {
            println!("  Description: {}", desc.dimmed());
        }

        Ok(())
    }

    /// Handler for the `list` command
    fn cmd_list(
        &self,
        service: &TodoService<crate::storage::JsonStorage>,
        all: bool,
        pending: bool,
        completed: bool,
    ) -> Result<(), CliError> {
        let tasks = if completed {
            service.list_completed_tasks()
        } else if pending {
            service.list_pending_tasks()
        } else if all {
            service.list_tasks()
        } else {
            // Default: show pending tasks
            service.list_pending_tasks()
        };

        if tasks.is_empty() {
            println!(
                "{}",
                "No tasks found. Use `todo add` to create one.".yellow()
            );
            return Ok(());
        }

        println!("{}", format!("Tasks ({}):\n", tasks.len()).bold());

        for (i, task) in tasks.iter().enumerate() {
            let status = if task.is_completed() {
                "✓".green().bold()
            } else {
                " ".dimmed()
            };
            let short_id = task.id.chars().take(8).collect::<String>();

            println!(
                "{}. [{}] {} - {}",
                (i + 1).to_string().blue().bold(),
                status,
                short_id.cyan(),
                task.title.white()
            );

            if let Some(desc) = &task.description {
                println!("   {}", format!("Description: {}", desc).dimmed());
            }
        }

        Ok(())
    }

    /// Handler for the `done` command
    fn cmd_done(
        &self,
        service: &TodoService<crate::storage::JsonStorage>,
        id: &str,
    ) -> Result<(), CliError> {
        // Find task by short ID prefix
        let task_id = self
            .find_task_by_short_id(service, id)
            .ok_or_else(|| CliError::TaskNotFound(id.to_string()))?;

        service.complete_task(&task_id).map_err(|e| match e {
            ServiceError::TaskNotFound(_) => CliError::TaskNotFound(id.to_string()),
            ServiceError::AlreadyInRequestedStatus(_) => CliError::AlreadyCompleted(id.to_string()),
            other => CliError::Service(other),
        })?;

        println!("{} {}", "✓ Task completed:".green().bold(), id.cyan());

        Ok(())
    }

    /// Handler for the `delete` command
    fn cmd_delete(
        &self,
        service: &TodoService<crate::storage::JsonStorage>,
        id: &str,
        force: bool,
    ) -> Result<(), CliError> {
        // Find task by short ID prefix
        let task_id = self
            .find_task_by_short_id(service, id)
            .ok_or_else(|| CliError::TaskNotFound(id.to_string()))?;

        // Get task for confirmation message
        let task = service
            .get_task(&task_id)
            .ok_or_else(|| CliError::TaskNotFound(id.to_string()))?;

        // Confirm deletion unless --force is used
        if !force {
            println!("Delete task: {}", task.title);
            print!("Are you sure? [y/N]: ");
            use std::io::Write;
            std::io::stdout().flush().unwrap();

            let mut input = String::new();
            std::io::stdin()
                .read_line(&mut input)
                .map_err(CliError::Io)?;

            if !input.trim().to_lowercase().starts_with('y') {
                println!("Deletion cancelled.");
                return Ok(());
            }
        }

        service.delete_task(&task_id).map_err(|e| match e {
            ServiceError::TaskNotFound(_) => CliError::TaskNotFound(id.to_string()),
            other => CliError::Service(other),
        })?;

        println!("{} {}", "✓ Task deleted:".red().bold(), id.cyan());

        Ok(())
    }

    /// Handler for the `edit` command
    fn cmd_edit(
        &self,
        service: &TodoService<crate::storage::JsonStorage>,
        id: &str,
        title: &Option<String>,
        description: &Option<String>,
    ) -> Result<(), CliError> {
        // Ensure at least one field is being updated
        if title.is_none() && description.is_none() {
            return Err(CliError::NoChanges);
        }

        // Find task by short ID prefix
        let task_id = self
            .find_task_by_short_id(service, id)
            .ok_or_else(|| CliError::TaskNotFound(id.to_string()))?;

        service
            .edit_task(&task_id, title.clone(), description.clone())
            .map_err(|e| match e {
                ServiceError::TaskNotFound(_) => CliError::TaskNotFound(id.to_string()),
                ServiceError::NoChanges => CliError::NoChanges,
                other => CliError::Service(other),
            })?;

        println!("{} {}", "✓ Task updated:".green().bold(), id.cyan());

        Ok(())
    }

    /// Finds a full task ID by a short ID prefix
    ///
    /// Searches for tasks whose ID starts with the given short ID.
    /// Returns None if no match or multiple matches found.
    fn find_task_by_short_id(
        &self,
        service: &TodoService<crate::storage::JsonStorage>,
        short_id: &str,
    ) -> Option<String> {
        let tasks = service.list_tasks();

        let matches: Vec<_> = tasks
            .iter()
            .filter(|t| t.id.starts_with(short_id))
            .collect();

        match matches.len() {
            0 => None,
            1 => Some(matches[0].id.clone()),
            _ => {
                eprintln!("Warning: Multiple tasks match ID '{}'", short_id);
                None
            }
        }
    }
}

/// CLI-specific errors
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// Service layer error
    #[error("Service error: {0}")]
    Service(#[from] ServiceError),

    /// Storage error
    #[error("Storage error: {0}")]
    Storage(#[from] crate::storage::StorageError),

    /// Task not found
    #[error("Task '{0}' not found\n\nHint: Use 'todo list' to see all available tasks")]
    TaskNotFound(String),

    /// Task already completed
    #[error("Task '{0}' is already completed\n\nHint: Use 'todo list --completed' to see completed tasks")]
    AlreadyCompleted(String),

    /// No changes provided
    #[error("No changes provided\n\nUsage: todo edit <id> -t <new_title> or -d <new_description>")]
    NoChanges,

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parse_add_command() {
        let cli = Cli::try_parse_from(["todo", "add", "Buy groceries"]).unwrap();
        assert!(matches!(cli.command, Commands::Add { .. }));
    }

    #[test]
    fn test_cli_parse_add_with_description() {
        let cli = Cli::try_parse_from(["todo", "add", "Buy groceries", "-d", "Get milk and eggs"])
            .unwrap();

        match cli.command {
            Commands::Add { title, description } => {
                assert_eq!(title, "Buy groceries");
                assert_eq!(description, Some("Get milk and eggs".to_string()));
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_parse_list_all() {
        let cli = Cli::try_parse_from(["todo", "list", "--all"]).unwrap();
        assert!(matches!(cli.command, Commands::List { all: true, .. }));
    }

    #[test]
    fn test_cli_parse_list_pending() {
        let cli = Cli::try_parse_from(["todo", "list", "--pending"]).unwrap();
        assert!(matches!(cli.command, Commands::List { pending: true, .. }));
    }

    #[test]
    fn test_cli_parse_list_completed() {
        let cli = Cli::try_parse_from(["todo", "list", "--completed"]).unwrap();
        assert!(matches!(
            cli.command,
            Commands::List {
                completed: true,
                ..
            }
        ));
    }

    #[test]
    fn test_cli_parse_done() {
        let cli = Cli::try_parse_from(["todo", "done", "abc123"]).unwrap();
        assert!(matches!(cli.command, Commands::Done { .. }));
    }

    #[test]
    fn test_cli_parse_delete() {
        let cli = Cli::try_parse_from(["todo", "delete", "abc123"]).unwrap();
        assert!(matches!(cli.command, Commands::Delete { force: false, .. }));
    }

    #[test]
    fn test_cli_parse_delete_force() {
        let cli = Cli::try_parse_from(["todo", "delete", "abc123", "--force"]).unwrap();

        match cli.command {
            Commands::Delete { force, .. } => {
                assert_eq!(force, true);
            }
            _ => panic!("Expected Delete command"),
        }
    }

    #[test]
    fn test_cli_parse_edit_title() {
        let cli = Cli::try_parse_from(["todo", "edit", "abc123", "-t", "New title"]).unwrap();

        match cli.command {
            Commands::Edit {
                title, description, ..
            } => {
                assert_eq!(title, Some("New title".to_string()));
                assert_eq!(description, None);
            }
            _ => panic!("Expected Edit command"),
        }
    }

    #[test]
    fn test_cli_parse_edit_both() {
        let cli = Cli::try_parse_from([
            "todo",
            "edit",
            "abc123",
            "-t",
            "New title",
            "-d",
            "New description",
        ])
        .unwrap();

        match cli.command {
            Commands::Edit {
                title, description, ..
            } => {
                assert_eq!(title, Some("New title".to_string()));
                assert_eq!(description, Some("New description".to_string()));
            }
            _ => panic!("Expected Edit command"),
        }
    }

    #[test]
    fn test_cli_parse_default_list() {
        let cli = Cli::try_parse_from(["todo", "list"]).unwrap();

        match cli.command {
            Commands::List {
                all,
                pending,
                completed,
            } => {
                assert_eq!(all, false);
                assert_eq!(pending, false);
                assert_eq!(completed, false);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_cli_version_message() {
        // --version should parse successfully
        let result = Cli::try_parse_from(["todo", "--version"]);
        // Clap returns Err when --version is used (to print version and exit)
        // We just verify it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_cli_empty_title() {
        // Empty title should parse - validation happens at service level
        let cli = Cli::try_parse_from(["todo", "add", ""]);
        assert!(cli.is_ok());
    }

    #[test]
    fn test_cli_list_all_flags() {
        let cli = Cli::try_parse_from(["todo", "list", "--all", "--pending"]).unwrap();
        match cli.command {
            Commands::List {
                all,
                pending,
                completed,
            } => {
                assert!(all);
                assert!(pending);
                assert!(!completed);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_cli_edit_title_only() {
        let cli = Cli::try_parse_from(["todo", "edit", "abc123", "-t", "New title"]).unwrap();
        match cli.command {
            Commands::Edit {
                title, description, ..
            } => {
                assert_eq!(title, Some("New title".to_string()));
                assert_eq!(description, None);
            }
            _ => panic!("Expected Edit command"),
        }
    }

    #[test]
    fn test_cli_edit_description_only() {
        let cli = Cli::try_parse_from(["todo", "edit", "abc123", "-d", "New desc"]).unwrap();
        match cli.command {
            Commands::Edit {
                title, description, ..
            } => {
                assert_eq!(title, None);
                assert_eq!(description, Some("New desc".to_string()));
            }
            _ => panic!("Expected Edit command"),
        }
    }

    #[test]
    fn test_cli_special_characters_in_title() {
        let cli = Cli::try_parse_from(["todo", "add", "Task with !@#$% symbols"]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert_eq!(title, "Task with !@#$% symbols");
            }
            _ => panic!("Expected Add command"),
        }
    }

    // ========== Edge Case Tests ==========

    #[test]
    fn test_cli_add_unicode_title() {
        let cli = Cli::try_parse_from(["todo", "add", "日本語のタスク"]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert_eq!(title, "日本語のタスク");
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_add_emoji_title() {
        let cli = Cli::try_parse_from(["todo", "add", "🎉 Celebration task 🎉"]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert_eq!(title, "🎉 Celebration task 🎉");
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_add_title_with_quotes() {
        let cli = Cli::try_parse_from(["todo", "add", "Title with \"quotes\""]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert_eq!(title, "Title with \"quotes\"");
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_add_title_with_apostrophes() {
        let cli = Cli::try_parse_from(["todo", "add", "Task's with apostrophes"]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert_eq!(title, "Task's with apostrophes");
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_add_very_long_title() {
        let long_title = "a".repeat(1000);
        let cli = Cli::try_parse_from(["todo", "add", &long_title]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert_eq!(title.len(), 1000);
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_add_title_with_newlines() {
        let cli = Cli::try_parse_from(["todo", "add", "Line 1\nLine 2"]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert!(title.contains('\n'));
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_list_all_combinations_of_flags() {
        // All flags together
        let cli =
            Cli::try_parse_from(["todo", "list", "--all", "--pending", "--completed"]).unwrap();
        match cli.command {
            Commands::List {
                all,
                pending,
                completed,
            } => {
                assert!(all);
                assert!(pending);
                assert!(completed);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_cli_list_short_flags() {
        let cli = Cli::try_parse_from(["todo", "list", "-a", "-p"]).unwrap();
        match cli.command {
            Commands::List { all, pending, .. } => {
                assert!(all);
                assert!(pending);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_cli_edit_empty_description() {
        let cli = Cli::try_parse_from(["todo", "edit", "abc123", "-d", ""]).unwrap();
        match cli.command {
            Commands::Edit { description, .. } => {
                assert_eq!(description, Some("".to_string()));
            }
            _ => panic!("Expected Edit command"),
        }
    }

    #[test]
    fn test_cli_edit_unicode_values() {
        let cli = Cli::try_parse_from(["todo", "edit", "abc123", "-t", "日本語", "-d", "Описание"])
            .unwrap();
        match cli.command {
            Commands::Edit {
                title, description, ..
            } => {
                assert_eq!(title, Some("日本語".to_string()));
                assert_eq!(description, Some("Описание".to_string()));
            }
            _ => panic!("Expected Edit command"),
        }
    }

    #[test]
    fn test_cli_delete_force_short_flag() {
        let cli = Cli::try_parse_from(["todo", "delete", "abc123", "-f"]).unwrap();
        match cli.command {
            Commands::Delete { force, .. } => {
                assert!(force);
            }
            _ => panic!("Expected Delete command"),
        }
    }

    #[test]
    fn test_cli_done_unicode_id() {
        let cli = Cli::try_parse_from(["todo", "done", "日本語ID"]).unwrap();
        match cli.command {
            Commands::Done { id } => {
                assert_eq!(id, "日本語ID");
            }
            _ => panic!("Expected Done command"),
        }
    }

    #[test]
    fn test_cli_add_with_backslashes() {
        let cli = Cli::try_parse_from(["todo", "add", "Path: C:\\Users\\test"]).unwrap();
        match cli.command {
            Commands::Add { title, .. } => {
                assert!(title.contains('\\'));
            }
            _ => panic!("Expected Add command"),
        }
    }

    #[test]
    fn test_cli_list_default_no_flags() {
        let cli = Cli::try_parse_from(["todo", "list"]).unwrap();
        match cli.command {
            Commands::List {
                all,
                pending,
                completed,
            } => {
                assert!(!all);
                assert!(!pending);
                assert!(!completed);
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_cli_add_description_with_special_chars() {
        let cli = Cli::try_parse_from(["todo", "add", "Task", "-d", "JSON: {\"key\": \"value\"}"])
            .unwrap();
        match cli.command {
            Commands::Add { description, .. } => {
                assert_eq!(description, Some("JSON: {\"key\": \"value\"}".to_string()));
            }
            _ => panic!("Expected Add command"),
        }
    }
}
