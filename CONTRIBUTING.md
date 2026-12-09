# Contributing to mcore

Thank you for your interest in contributing to Maelstorm Core! This document outlines the process and guidelines for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Code Style](#code-style)
- [Testing](#testing)
- [Documentation](#documentation)
- [Pull Request Process](#pull-request-process)
- [Release Process](#release-process)

## Code of Conduct

This project adheres to the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code. Please report unacceptable behavior to conduct@maelstorm.org.

## Getting Started

### Prerequisites

- Rust 1.85+ (see `rust-toolchain.toml`)
- `cargo-rdme` for README generation: `cargo install cargo-rdme --locked`

### Setup

```bash
# Clone the repository
git clone https://github.com/MaelstormLinux/mcore.git
cd mcore

# Install development tools
rustup component add rustfmt clippy

# Verify setup
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets --all-features
```

## Development Workflow

### Branch Strategy

- `main` — Stable releases only
- `develop` — Integration branch for next release
- Feature branches — `feature/<short-description>`
- Fix branches — `fix/<short-description>`
- Docs branches — `docs/<short-description>`

### Making Changes

1. **Create an issue** for significant changes (features, breaking changes, architectural decisions)
2. **Fork and branch** from `develop` (or `main` for hotfixes)
3. **Make atomic commits** with clear messages
4. **Run the full test suite** before pushing
5. **Open a PR** against `develop`

### Commit Message Format

We follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `perf`, `ci`

Examples:
```
feat(identifiers): add CollectionId type
fix(validation): handle empty domain labels correctly
docs(readme): add quick start example
test(evidence): add property-based tests for hashing
```

## Code Style

### Rust Style

- **Edition**: 2024
- **Formatting**: `cargo fmt` (enforced in CI)
- **Linting**: `cargo clippy -- -D warnings` (enforced in CI)
- **Documentation**: All public items must have doc comments

### Guidelines

1. **No `unwrap()` in production code** — Use proper error handling with `?` or `match`
2. **No unnecessary `unsafe`** — Document any `unsafe` blocks with `/// Safety:`
3. **Prefer `Result<T, Error>`** over `Option<T>` for fallible operations
4. **Use `#[must_use]`** for builder methods and constructors
5. **Keep functions small** — Prefer composition over large functions
6. **Document public APIs** — Every public type, function, and method needs docs
7. **Use `const` where possible** — For compile-time constants and methods

### Architecture Rules

- **No GUI dependencies** — mcore is a pure data library
- **No database dependencies** — Persistence is `mstore`'s responsibility
- **No networking** — No HTTP clients, no scraping
- **No app logic** — Domain models only, no business logic
- **Stable interfaces** — SemVer for all public APIs
- **No global state** — Thread-safe, stateless design

## Testing

### Running Tests

```bash
# All tests
cargo test --all-targets --all-features

# Unit tests only
cargo test --lib --all-features

# Integration tests only
cargo test --test integration_tests --all-features

# Doctests
cargo test --doc --all-features

# Property-based tests
cargo test --proptest --all-features
```

### Test Guidelines

1. **Unit tests** — In `#[cfg(test)]` modules next to the code
2. **Integration tests** — In `tests/` directory
3. **Property-based tests** — Use `proptest` for invariants
4. **Doctests** — All examples in doc comments must compile and run
5. **Coverage** — Aim for >90% line coverage

### Test Naming

```rust
#[test]
fn test_<function>_<scenario>_<expected>() {
    // ...
}

// Examples:
test_entity_builder_missing_name_returns_error()
test_validate_domain_rejects_trailing_dot()
test_compute_hash_matches_known_values()
```

## Documentation

### Building Docs

```bash
# Local preview
cargo doc --all-features --open

# Check for broken links
cargo doc --all-features --no-deps 2>&1 | grep -i "warning.*link"
```

### README Generation

The README is generated from lib.rs doc comments using `cargo-rdme`:

```bash
# Update README.md from source
cargo rdme

# Verify README is in sync
cargo rdme --check
```

### Documentation Standards

- **What and How first** — Explain what the type/function does, then how to use it
- **Examples** — Include runnable examples for all public APIs
- **Error docs** — Document all error variants with `#[doc = "..."]`
- **Panics** — Document any panic conditions with `# Panics`
- **Safety** — Document `unsafe` requirements with `# Safety`

## Pull Request Process

### Before Submitting

- [ ] All CI checks pass (fmt, clippy, test, docs, audit)
- [ ] Tests added for new functionality
- [ ] Documentation updated (doc comments, README if needed)
- [ ] Changelog entry added (see [Release Process](#release-process))
- [ ] No `unwrap()` or `expect()` in new production code
- [ ] No new `unsafe` without documentation

### Review Process

1. **Automated checks** must pass
2. **At least one approval** from a maintainer
3. **No unresolved conversations**
4. **Squash and merge** to `develop` (or `main` for hotfixes)

### PR Template

```markdown
## Summary
Brief description of changes.

## Type
- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Refactor
- [ ] Performance
- [ ] Test

## Testing
- [ ] Unit tests added/updated
- [ ] Integration tests added/updated
- [ ] Doctests verified
- [ ] Property-based tests (if applicable)

## Checklist
- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy -- -D warnings` passes
- [ ] `cargo test --all-targets --all-features` passes
- [ ] `cargo doc --all-features` passes
- [ ] Changelog entry added
```

## Release Process

### Versioning

We follow [Semantic Versioning](https://semver.org/):
- **MAJOR** — Breaking API changes
- **MINOR** — New functionality, backward compatible
- **PATCH** — Bug fixes, backward compatible

### Release Steps

1. **Update version** in `Cargo.toml`
2. **Update CHANGELOG.md** with release notes
3. **Create release PR** against `main`
4. **Merge to `main`** after CI passes
5. **Tag release**: `git tag v<version> && git push --tags`
6. **GitHub Actions** publishes to crates.io automatically
7. **Update `develop`** with any post-release fixes

### Changelog Format

See [CHANGELOG.md](CHANGELOG.md) for the format. Each entry should reference the PR number.

---

## Questions?

- **GitHub Discussions** — For design questions and RFCs
- **GitHub Issues** — For bugs and feature requests
- **Discord** — [Maelstorm Community](https://discord.gg/maelstorm) (if available)

Thank you for contributing to Maelstorm Core!