# Release Checklist

Use this checklist when preparing a new release of todo-cli.

## Pre-Release

- [ ] All tests passing: `cargo test --all`
- [ ] No clippy warnings: `cargo clippy`
- [ ] Code formatted: `cargo fmt --check`
- [ ] Documentation builds: `cargo doc`
- [ ] Version number updated in `Cargo.toml`
- [ ] CHANGELOG.md updated with release notes
- [ ] README.md is up to date
- [ ] LICENSE file present
- [ ] Manual testing completed

## Building Release

- [ ] Clean build: `cargo clean && cargo build --release`
- [ ] Binary size verified (< 5MB)
- [ ] Test binary: `./target/release/todo --version`
- [ ] Test all commands work:
  - [ ] `./target/release/todo add "Test task"`
  - [ ] `./target/release/todo list`
  - [ ] `./target/release/todo done <id>`
  - [ ] `./target/release/todo edit <id> -t "Updated"`
  - [ ] `./target/release/todo delete <id> --force`
- [ ] Create release archive:
  - [ ] `cd target/release && tar -czf todo-x86_64-unknown-linux-gnu.tar.gz todo`
  - [ ] `cd target/release && tar -czf todo-x86_64-apple-darwin.tar.gz todo`
- [ ] Generate SHA256 checksums: `sha256sum todo-x86_64-*.tar.gz > SHA256SUMS`

## Publishing

### crates.io

- [ ] Login to crates.io: `cargo login`
- [ ] Dry-run publish: `cargo publish --dry-run`
- [ ] Publish: `cargo publish`
- [ ] Verify on https://crates.io/crates/todo-cli
- [ ] Test installation: `cargo install todo-cli`

### GitHub Release

- [ ] Tag version: `git tag v0.1.0`
- [ ] Push tag: `git push origin v0.1.0`
- [ ] Create GitHub release at https://github.com/xkillx/rust-todo-cli/releases/new
- [ ] Attach release artifacts (tarballs)
- [ ] Copy CHANGELOG entry to release notes
- [ ] Link release to crates.io

## Post-Release

- [ ] Update version to next dev version (e.g., 0.2.0-dev)
- [ ] Create new "Unreleased" section in CHANGELOG
- [ ] Update CLAUDE.md if needed
- [ ] Announce on social media (optional)
- [ ] Monitor for issues and PRs

## Release Notes Template

```markdown
## todo-cli v0.1.0

todo-cli is a fast, ergonomic CLI task manager built with Rust.

### Installation

```bash
cargo install todo-cli
```

### What's New

This is the initial release of todo-cli with the following features:

- Add tasks with title and optional description
- List tasks with filtering (--all, --pending, --completed)
- Mark tasks as completed
- Edit task title and description
- Delete tasks with confirmation prompt
- Short ID support (first 8 characters of UUID)
- Colored terminal output
- Persistent JSON storage in `~/.todo/tasks.json`
- Shell completions for bash, zsh, fish, and powershell

### Downloads

- [Linux x86_64](todo-x86_64-unknown-linux-gnu.tar.gz) ([SHA256](SHA256SUMS))
- [macOS x86_64](todo-x86_64-apple-darwin.tar.gz) ([SHA256](SHA256SUMS))

### Documentation

- [GitHub](https://github.com/xkillx/rust-todo-cli)
- [crates.io](https://crates.io/crates/todo-cli)
- [Docs.rs](https://docs.rs/todo-cli)

### Full Changelog

https://github.com/xkillx/rust-todo-cli/blob/main/CHANGELOG.md
```

## Quick Test Commands

```bash
# Fresh start
rm ~/.todo/tasks.json

# Complete workflow test
./target/release/todo add "Release test task 1"
./target/release/todo add "Release test task 2" -d "This is a test"
./target/release/todo list
./target/release/todo list --all
./target/release/todo list --pending
./target/release/todo list --completed

# Get first task ID and mark done
ID=$(./target/release/todo list | head -n 1 | awk '{print $3}' | head -c8)
./target/release/todo done "$ID"
./target/release/todo list

# Edit task
./target/release/todo edit "$ID" -t "Updated release test"

# Delete task
./target/release/todo delete "$ID" --force
./target/release/todo list

# Test shell completions
./target/release/todo --completion bash
./target/release/todo --completion zsh
```

## Verification Checklist

After release, verify:

- [ ] Can install from crates.io
- [ ] All commands work in installed version
- [ ] Shell completions work
- [ ] Documentation is accessible
- [ ] No critical bugs reported within 24 hours
