# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial release of todo CLI
- Add tasks with title and optional description
- List tasks with filtering (--all, --pending, --completed)
- Mark tasks as completed
- Edit task title and description
- Delete tasks with confirmation prompt
- Short ID support (first 8 characters of UUID)
- Colored terminal output
- Persistent JSON storage in `~/.todo/tasks.json`
- Comprehensive error messages with helpful hints
- Input validation (empty titles, max length 200 characters)
- Shell completions for bash, zsh, fish, and powershell

### Changed
- N/A (initial release)

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

## [0.1.0] - 2025-02-02

### Added
- Initial release
- All core CRUD operations (Create, Read, Update, Delete)
- JSON persistence with atomic writes
- CLI with clap derive API
- Colorized terminal output
- Short ID lookup system
- Comprehensive test suite (100+ tests)
- Layered architecture (cli, service, storage, model)

---

[Unreleased]: https://github.com/xkillx/rust-todo-cli/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/xkillx/rust-todo-cli/releases/tag/v0.1.0
