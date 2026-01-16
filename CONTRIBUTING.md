# Contributing to Ghost-Shell

Thank you for your interest in contributing to Ghost-Shell! This document provides guidelines and instructions for contributors.

## Code of Conduct

Be respectful, inclusive, and collaborative. We're building a tool to help developers, so let's maintain a helpful community.

## Getting Started

### 1. Fork and Clone

```bash
git clone https://github.com/YOUR_USERNAME/ghost-shell.git
cd ghost-shell
```

### 2. Set Up Development Environment

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install development dependencies
cargo install cargo-watch cargo-audit cargo-clippy rustfmt

# Build project
cargo build
```

### 3. Run Tests

```bash
cargo test --workspace
```

## Development Workflow

### Branch Naming

- Feature: `feature/description`
- Bug fix: `fix/description`
- Documentation: `docs/description`

### Code Style

We use `rustfmt` and `clippy` for code formatting and linting:

```bash
# Format code
cargo fmt --all

# Run linter
cargo clippy --all-targets --all-features

# Fix lint warnings
cargo clippy --fix
```

### Commit Messages

Follow conventional commits:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation
- `test`: Tests
- `refactor`: Code refactoring
- `perf`: Performance improvement
- `chore`: Build/tooling changes

Example:
```
feat(cli): add memory pack compression

Implement gzip compression for memory packs to reduce
file size by ~60%.

Closes #123
```

## Areas for Contribution

### High Priority

1. **Vector Embeddings** - Integrate nomic-embed-text for semantic search
2. **Age Encryption** - Implement memory pack encryption
3. **Shell Tests** - Test compatibility with tmux, screen, etc.
4. **Performance** - Optimize query speed, reduce memory usage

### Medium Priority

1. **Plugin System** - WASM plugin support
2. **Fish Shell** - Improve fish integration
3. **Documentation** - Tutorials, examples, recipes
4. **Testing** - Increase test coverage

### Good First Issues

- Add more gitleaks patterns for secret detection
- Improve error messages
- Add configuration validation
- Write integration tests
- Fix typos in documentation

## Testing Guidelines

### Unit Tests

```rust
#[test]
fn test_feature() {
    // Arrange
    let input = setup_test_data();
    
    // Act
    let result = function_under_test(input);
    
    // Assert
    assert_eq!(result, expected);
}
```

### Integration Tests

Place integration tests in `crates/ghost-core/src/tests.rs` or create new test files.

### Running Tests

```bash
# All tests
cargo test

# Specific crate
cargo test -p ghost-core

# With output
cargo test -- --nocapture

# Single test
cargo test test_name
```

## Pull Request Process

### 1. Create PR

- Branch from `main`
- Write descriptive title and description
- Reference related issues
- Add tests for new features
- Update documentation

### 2. PR Checklist

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Code formatted with `rustfmt`
- [ ] Passes `clippy` lints
- [ ] Documentation updated
- [ ] Changelog updated (if user-facing)

### 3. Review Process

- Maintainers will review within 7 days
- Address feedback in new commits
- Squash commits before merge

## Architecture Guidelines

### Crate Organization

```
ghost-core/    # Shared models and utilities
ghost-daemon/  # Background daemon
ghost-cli/     # Command-line interface
```

### Module Structure

- Keep modules focused and cohesive
- Use `pub(crate)` for internal APIs
- Document public APIs
- Avoid circular dependencies

### Error Handling

Use `anyhow::Result` for CLI/high-level operations:
```rust
pub fn operation() -> Result<()> {
    do_thing().context("Failed to do thing")?;
    Ok(())
}
```

Use `thiserror` for library errors with custom error types.

### Dependencies

- Prefer lightweight dependencies
- Avoid unmaintained crates
- Check license compatibility (MIT/Apache-2.0)
- Justify new dependencies in PR description

## Security

### Reporting Vulnerabilities

**DO NOT** create public issues for security vulnerabilities.

Email: security@ghost-shell.dev (or create private GitHub security advisory)

### Security Best Practices

- Never log sensitive data
- Validate all user input
- Use constant-time comparisons for secrets
- Follow OWASP guidelines
- Run `cargo audit` regularly

## Documentation

### Code Documentation

```rust
/// Brief description of function.
///
/// More detailed explanation of what the function does,
/// including edge cases and important behavior.
///
/// # Arguments
///
/// * `param1` - Description of param1
///
/// # Returns
///
/// Description of return value
///
/// # Errors
///
/// Description of when errors occur
///
/// # Example
///
/// ```
/// use ghost_core::function;
/// let result = function(input);
/// assert_eq!(result, expected);
/// ```
pub fn function(param1: Type) -> Result<ReturnType> {
    // implementation
}
```

### README Updates

Update README.md when adding:
- New features
- New commands
- Configuration options
- Dependencies

## Community

### Communication Channels

- GitHub Issues - Bug reports, feature requests
- GitHub Discussions - Questions, ideas, showcase
- Discord (coming soon) - Real-time chat

### Getting Help

- Read documentation first
- Search existing issues
- Provide minimal reproduction
- Include system info (OS, Rust version, ghost version)

---

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

---

Thank you for contributing to Ghost-Shell! 🎉
