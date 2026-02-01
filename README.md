# todo

A fast, ergonomic CLI task manager built with Rust.

## Features

- **Fast and lightweight** - Built with Rust for instant startup and responsive performance
- **Simple, intuitive interface** - Natural commands that do exactly what you expect
- **Persistent storage** - Tasks saved locally in JSON format
- **Clean output** - Color-coded, readable task display
- **Short ID support** - Use first 8 characters of UUID for quick task operations
- **Comprehensive** - Create, read, update, delete, and search tasks

## Installation

### From Crates.io (recommended)

```bash
cargo install todo-cli
```

### From Source

```bash
# Clone the repository
git clone https://github.com/xkillx/rust-todo-cli.git
cd rust-todo-cli

# Install
cargo install --path .
```

### Using cargo-binstall

```bash
cargo binstall todo-cli
```

## Quick Start

```bash
# Add a new task
todo add "Buy groceries"

# Add a task with description
todo add "Finish project" -d "Complete the Rust CLI todo app"

# List all pending tasks
todo list

# List all tasks (including completed)
todo list --all

# Mark a task as completed
todo done a1b2c3d4

# Edit a task
todo edit a1b2c3d4 -t "Buy groceries and cook dinner"

# Delete a task
todo delete a1b2c3d4
# Or skip confirmation
todo delete a1b2c3d4 --force
```

## Usage

### Adding Tasks

```bash
# Simple task
todo add "Task title"

# Task with description
todo add "Task title" -d "Detailed description"

# Multi-word description
todo add "Meeting" -d "Discuss project roadmap with the team"
```

### Listing Tasks

```bash
# Show pending tasks (default)
todo list

# Show all tasks
todo list --all

# Show only pending tasks
todo list --pending

# Show only completed tasks
todo list --completed
```

### Completing Tasks

```bash
# Mark task as done (use short ID)
todo done a1b2c3d4
```

### Editing Tasks

```bash
# Update title
todo edit a1b2c3d4 -t "New title"

# Update description
todo edit a1b2c3d4 -d "New description"

# Update both
todo edit a1b2c3d4 -t "New title" -d "New description"

# Clear description
todo edit a1b2c3d4 -d ""
```

### Deleting Tasks

```bash
# Delete with confirmation
todo delete a1b2c3d4

# Delete without confirmation
todo delete a1b2c3d4 --force
```

## Storage

Tasks are stored in `~/.todo/tasks.json` by default. The storage location can be viewed by inspecting the file:

```bash
cat ~/.todo/tasks.json | jq
```

To backup your tasks:

```bash
cp ~/.todo/tasks.json ~/todo-backup-$(date +%Y%m%d).json
```

## Shell Completion

### Bash

Add to `~/.bashrc`:
```bash
eval "$(todo --completion bash)"
```

### Zsh

Add to `~/.zshrc`:
```bash
eval "$(todo --completion zsh)"
```

### Fish

Add to `~/.config/fish/completions/todo.fish`:
```bash
todo --completion fish > ~/.config/fish/completions/todo.fish
```

### PowerShell

Add to your PowerShell profile:
```powershell
todo --completion powershell | Out-String | Invoke-Expression
```

## Development

### Project Structure

```
src/
├── main.rs       # Entry point
├── lib.rs        # Library exports
├── cli/          # CLI layer
├── model/        # Domain models
├── service/      # Business logic
└── storage/      # Persistence layer
```

### Building from Source

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Check code
cargo check
cargo clippy
```

### Running Tests

```bash
# Run all tests
cargo test --all

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_add_task

# Run integration tests
cargo test --test cli_integration
```

## Architecture

The application follows a **layered architecture**:

- **CLI Layer** - Command parsing and user interaction
- **Service Layer** - Business logic and validation
- **Storage Layer** - Persistence abstraction
- **Model Layer** - Domain entities

This design ensures:
- Clear separation of concerns
- Easy testing
- Extensibility
- Maintainability

## Configuration

Currently, `todo` does not require any configuration. It works out of the box with sensible defaults:

- Storage location: `~/.todo/tasks.json`
- Task ID format: UUID (displayed as 8-character short ID)

## FAQ

**Q: How do I migrate my tasks to another machine?**

A: Copy `~/.todo/tasks.json` to the same location on the new machine.

**Q: Can I use a different storage location?**

A: Currently, the storage location is fixed. This feature may be added in the future.

**Q: Why are only the first 8 characters of the UUID shown?**

A: This makes the CLI more ergonomic while still providing unique IDs. The full UUID is stored internally.

**Q: What happens if two tasks have the same short ID prefix?**

A: The application will warn you and require using more characters from the UUID.

**Q: Is my data private?**

A: Yes! All data is stored locally on your machine. Nothing is sent to any server.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- CLI parsing powered by [clap](https://github.com/clap-rs/clap)
- Inspired by various todo applications

## Roadmap

Potential future enhancements:

- [ ] Task priorities (low/medium/high)
- [ ] Task tags/categories
- [ ] Search functionality
- [ ] Due dates
- [ ] Task sorting
- [ ] Import/export (JSON, CSV)
- [ ] Configuration file support
- [ ] Custom storage locations

## Support

- Create an issue on [GitHub](https://github.com/xkillx/rust-todo-cli/issues)
- Check existing [documentation](https://github.com/xkillx/rust-todo-cli/wiki)

---

**Made with Rust** | [GitHub](https://github.com/xkillx/rust-todo-cli) | [crates.io](https://crates.io/crates/todo-cli)
