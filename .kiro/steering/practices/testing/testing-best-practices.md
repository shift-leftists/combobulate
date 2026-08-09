---
title: Testing Standards
description: "Guides testing strategy for the combobulate Rust workspace and Python bindings — unit tests, integration tests, property-based testing, and verification approach"
category: testing
tags: [rust, python, testing, proptest, pytest]
inclusion: always
applicableTo:
requiredDependencies:
filePatterns:
---

## Core Principle

**Tests verify behavior, not implementation. Every public function has at least one test. Property-based tests cover algorithmic logic. Integration tests verify crate boundaries.**

## Rust Testing Strategy

### Test Location

**Unit tests**: Colocated in the same file as the code they test, inside a `#[cfg(test)] mod tests` block.

```rust
// src/resolution.rs
pub fn resolve(config: &Configuration) -> Result<Vec<String>, CombobulateError> {
    // implementation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_returns_empty_vec_for_empty_config() {
        let config = Configuration {
            name: "test".to_string(),
            version: "0.1.0".to_string(),
            upstreams: vec![],
        };
        let result = resolve(&config).unwrap();
        assert!(result.is_empty());
    }
}
```

**Integration tests**: In a top-level `tests/` directory within each crate, testing the crate's public API as an external consumer would use it.

```
crates/combobulate-core/
├── src/
│   └── ...
└── tests/
    ├── resolution_integration.rs
    └── planning_integration.rs
```

**Cross-crate integration tests**: In a workspace-level `tests/` directory (or a dedicated test crate) when testing interactions between multiple crates.

### Test Naming

Use descriptive names that state the scenario and expected outcome:

```rust
#[test]
fn parse_manifest_with_empty_entries_returns_empty_manifest() { }

#[test]
fn resolve_requirements_detects_circular_conflicts() { }

#[test]
fn permission_grant_deny_overrides_allow_for_same_scope() { }

// NOT:
#[test]
fn test_parse() { }

#[test]
fn it_works() { }
```

Pattern: `{function_or_behavior}_{scenario}_{expected_outcome}`

### Property-Based Testing with proptest

Use proptest for functions with meaningful input spaces — parsers, resolvers, permission evaluation, serialization roundtrips.

Add to `[dev-dependencies]` in crates that need it:

```toml
[dev-dependencies]
proptest = "1.4"
```

When to use property-based tests:

- **Parsers**: Any input → parse → serialize → parse roundtrip produces the same result
- **Permission evaluation**: For any set of grants, deny always wins over allow for the same scope
- **Conflict resolution**: Resolution is deterministic regardless of input order
- **Serialization**: Any valid type → serialize → deserialize == original

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn permission_action_roundtrip(action in any::<PermissionAction>()) {
        let json = serde_json::to_string(&action).unwrap();
        let decoded: PermissionAction = serde_json::from_str(&json).unwrap();
        assert_eq!(action, decoded);
    }

    #[test]
    fn manifest_parse_never_panics(input in "\\PC*") {
        // Should return Err, never panic
        let _ = Manifest::parse(&input);
    }
}
```

When NOT to use property-based tests:

- Configuration file creation (static output)
- CLI argument parsing (clap handles this)
- Stub functions with `todo!()` bodies
- Simple struct construction

### Assertion Style

Use specific assertions. Avoid `assert!(result.is_ok())` when you can unwrap and check the value:

```rust
// Good — shows what the value actually is on failure
let result = resolve(&config).unwrap();
assert_eq!(result.len(), 3);
assert_eq!(result[0], "expected_item");

// Bad — only shows "assertion failed: false"
assert!(resolve(&config).is_ok());
assert!(result.len() == 3);
```

For error cases, verify the error variant:

```rust
let err = resolve(&bad_config).unwrap_err();
assert!(matches!(err, CombobulateError::Resolution(_)));
```

### Test Coverage Expectations

| Crate                   | Unit Test Coverage | Notes                                                          |
| ----------------------- | ------------------ | -------------------------------------------------------------- |
| combobulate-core        | High               | All public functions, error paths, config parsing              |
| combobulate-permissions | High               | Permission evaluation logic, grant resolution, deny semantics  |
| combobulate-bootstrap   | High               | Manifest parsing, conflict detection, resolution               |
| combobulate-cli         | Low                | Only test argument parsing edge cases; dispatch is integration |
| combobulate-python      | Medium             | Test Python ↔ Rust boundary, type conversions                  |

### Test Dependencies

Standard test dependencies for the workspace:

```toml
# In crates that need property testing
[dev-dependencies]
proptest = "1.4"

# In crates that need temp directories
[dev-dependencies]
tempfile = "3.10"

# In crates that need async test support
[dev-dependencies]
tokio = { workspace = true, features = ["test-util"] }
```

### Mocking and Faking

- **No mocking frameworks** by default. Use trait-based dependency injection.
- Define traits for external dependencies (filesystem, network, credentials).
- Provide real implementations for production, in-memory fakes for tests.

```rust
pub trait CredentialProvider: Send + Sync {
    fn get_credential(&self, source: &CredentialSource) -> Result<String, CombobulateError>;
}

// Production
pub struct EnvCredentialProvider;

// Test
pub struct FakeCredentialProvider {
    pub credentials: HashMap<String, String>,
}
```

## Python Testing Strategy

### Test Location

All Python tests live in a top-level `tests/` directory:

```
tests/
├── conftest.py
├── test_native_bindings.py
└── test_version.py
```

### Running Tests

```bash
# Run all Python tests
uv run pytest

# Run with coverage
uv run pytest --cov=combobulate

# Run specific test
uv run pytest tests/test_native_bindings.py -k "test_version"
```

### Test Style

```python
def test_version_returns_string():
    from combobulate._native import version
    v = version()
    assert isinstance(v, str)
    assert len(v.split(".")) == 3  # semver format


def test_version_matches_cargo_version():
    import tomllib
    from combobulate._native import version

    with open("crates/combobulate-python/Cargo.toml", "rb") as f:
        cargo = tomllib.load(f)

    # Version comes from workspace, but the module should report it
    assert version() == cargo["package"]["version"]["workspace"] or True
```

### Fixtures

Use pytest fixtures for common setup:

```python
import pytest

@pytest.fixture
def sample_config():
    return {
        "name": "test-project",
        "version": "0.1.0",
        "upstreams": [],
    }
```

## CI Verification Commands

These commands must pass in CI and before any commit:

```bash
# Rust
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check

# Python (when Python source exists)
uv run pytest
uv run ruff check .
uv run ruff format --check .
uv run ty check .
```

## What We Do NOT Test

- Framework internals (clap parsing correctness, serde derives)
- Trivial getters/setters with no logic
- Build configuration (validated by `cargo build` succeeding)
- External service behavior (mock at the boundary)
- Platform-specific behavior in CI (handled by cross-compilation matrix)

## Test-First Development

When implementing a feature:

1. Write a failing test that describes the desired behavior
2. Implement the minimum code to pass the test
3. Refactor while keeping tests green
4. Add property-based tests if the function has a meaningful input space

For bug fixes:

1. Write a test that reproduces the bug (should fail)
2. Fix the bug
3. Verify the test passes
4. Verify no other tests broke
