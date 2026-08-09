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

**Follow the Testing Pyramid and Red-Green TDD.** Tests verify behavior, not
implementation. Every public function has at least one test; Property-Based Testing covers
algorithmic logic; integration tests verify crate boundaries. For bug fixes, the failing
reproduction test comes first. Deltas and deterministic house choices below — everything
else is the canonical method.

## Rust

### Layout and naming

Standard Cargo test layout (colocated `#[cfg(test)] mod tests`; per-crate `tests/` for
public-API integration tests). One delta: cross-crate integration tests live in a
workspace-level `tests/` directory or dedicated test crate.

Test names state scenario and outcome: `{function_or_behavior}_{scenario}_{expected_outcome}`
(e.g. `permission_grant_deny_overrides_allow_for_same_scope`, never `test_parse` /
`it_works`).

### Property-Based Testing (proptest)

Use proptest for functions with meaningful input spaces. The house properties to cover:

- **Parsers**: parse → serialize → parse roundtrip is identity; arbitrary input never
  panics (returns `Err`).
- **Effective Permission**: for any grant set, deny always wins for the same scope.
- **Conflict resolution**: deterministic regardless of input order.
- **Serialization**: serialize → deserialize == original.

Do NOT property-test: static output generation, clap parsing, `todo!()` stubs, simple
struct construction.

### Assertions

Assert specific values (`assert_eq!` on unwrapped results), never bare
`assert!(result.is_ok())`. Verify error variants with
`assert!(matches!(err, CombobulateError::Resolution(_)))`.

### Test Doubles

Per Meszaros: hand-rolled **Fakes** via trait-based dependency injection — no mocking
frameworks. Define traits for external dependencies (filesystem, network, credentials);
production implementations plus in-memory fakes (e.g. `EnvCredentialProvider` /
`FakeCredentialProvider`).

### Coverage expectations

| Crate                   | Unit Test Coverage | Notes                                                          |
| ----------------------- | ------------------ | -------------------------------------------------------------- |
| combobulate-core        | High               | All public functions, error paths, config parsing              |
| combobulate-permissions | High               | Permission evaluation logic, grant resolution, deny semantics  |
| combobulate-bootstrap   | High               | Manifest parsing, conflict detection, resolution               |
| combobulate-cli         | Low                | Only test argument parsing edge cases; dispatch is integration |
| combobulate-python      | Medium             | Test Python ↔ Rust boundary, type conversions                  |

### Dev-dependencies

```toml
proptest = "1.4"                                          # property testing
tempfile = "3.10"                                         # temp directories
tokio = { workspace = true, features = ["test-util"] }    # async tests
```

## Python

Standard pytest conventions (fixtures in `conftest.py`, plain `test_*` functions,
`assert`). Tests live in the top-level `tests/` directory. Run via `uv run pytest`
(`--cov=combobulate` for coverage). Focus: the Python ↔ Rust boundary and type
conversions, not re-testing Rust logic through the bindings.

## CI Verification Commands

These must pass in CI and before any commit:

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

Don't over-test: framework internals (clap, serde derives), trivial getters/setters,
build configuration (validated by `cargo build`), external service behavior (fake at the
boundary), platform-specific behavior in CI (handled by the cross-compilation matrix).
