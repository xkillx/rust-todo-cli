//! # Rust CLI Todo Application
//!
//! A fast, ergonomic CLI task manager built with Rust.
//!
//! ## Architecture
//!
//! The application is organized into layers:
//!
//! - **[`model`]([`crate::model`])** - Domain entities (Task, TaskStatus)
//! - **[`storage`]([`crate::storage`])** - Persistence abstraction and JSON implementation
//! - **[`service`]([`crate::service`])** - Business logic and CRUD operations
//! - **[`cli`]([`crate::cli`])** - Command-line interface (binary-only)
//!
//! ## Example
//!
//! ```rust,no_run
//! use todo::{model::Task, service::TodoService, storage::JsonStorage};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // Create a storage backend
//! let storage = JsonStorage::new()?;
//!
//! // Create the service
//! let mut service = TodoService::new(storage)?;
//!
//! // Add a task
//! let task = service.add_task("Buy groceries".to_string(), None)?;
//! println!("Added task: {}", task.title);
//!
//! // List tasks
//! let tasks = service.list_tasks();
//! println!("Total tasks: {}", tasks.len());
//! # Ok(())
//! # }
//! ```
//!
//! ## Features
//!
//! - **Fast & lightweight** - Built with Rust for instant startup
//! - **Persistent storage** - JSON file-based storage in `~/.todo/tasks.json`
//! - **Clean architecture** - Layered design for maintainability
//! - **Type-safe** - Leverages Rust's type system for correctness
//! - **Well-tested** - Comprehensive unit and integration tests

pub mod cli;
pub mod model;
pub mod service;
pub mod storage;
