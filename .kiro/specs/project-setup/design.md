# Design Document: Project Setup

## Overview

This design describes the initial scaffolding of the combobulate workspace — a multi-crate Rust workspace with Python bindings, pre-commit hook integration, and IDE configuration. The goal is a compilable project structure with stub implementations following deep module architecture principles observed in reference projects (uv, typst, ruff).

All Rust code in this phase is stubs (`todo!()` or placeholder types). Configuration files (Cargo manifests, toolchain config, formatting rules, IDE settings) are complete and final. The scaffold must pass `cargo build --workspace`, `cargo clippy --workspace`, and `cargo fmt --check` without errors or warnings from the first commit.

## Architecture

### Design Principles

1. **Deep Modules** — Each crate provides meaningful functionality behind a narrow public API. No trivial wrapper or pass-through crates.
2. **Strict Dependency Direction** — Dependencies form a DAG rooted at `combobulate-core`. No cycles. CLI depends on domain crates; domain crates depend on core and may depend on sibling domain crates where composition is natural (e.g., transport uses permission grant types).
3. **Workspace-Level Shared Dependencies** — External crate versions declared once in the root `Cargo.toml` and referenced by members via `workspace = true`.
4. **Dual-Language Quality** — Rust enforced by rustfmt + clippy; Python enforced by ruff + ty. Both enforced from the same repository root.

### Crate Dependency Graph

```mermaid
graph TD
    CLI[combobulate-cli] --> CORE[combobulate-core]
    CLI --> PERM[combobulate-permissions]
    CLI --> BOOT[combobulate-bootstrap]
    CLI --> TRANS[combobulate-transport]
    PERM --> CORE
    BOOT --> CORE
    TRANS --> CORE
    TRANS --> PERM
    PY[combobulate-python] --> CORE
```

There are no cycles. `combobulate-core` has zero workspace-internal dependencies. `combobulate-transport` depends on both `combobulate-core` (for error types and config) and `combobulate-permissions` (for `PermissionGrant` which it associates with upstream sources).

## Components and Interfaces

### File Tree

```
combobulate/
├── Cargo.toml                  # Workspace manifest
├── Cargo.lock                  # Tracked in VCS
├── rust-toolchain.toml         # Stable channel
├── rustfmt.toml                # edition = "2021"
├── clippy.toml                 # Lint config
├── pyproject.toml              # Python workspace: maturin, ruff, ty, uv
├── uv.lock                     # Python lockfile (generated)
├── .pre-commit-hooks.yaml      # Hooks for consuming projects
├── .gitignore                  # Already exists
├── .vscode/
│   └── settings.json           # Shared IDE settings
├── assets/
│   └── images/
│       └── banner.jpg          # Hero image for README
├── README.md                   # Project description
├── LICENSE                     # MIT (already exists)
└── crates/
    ├── combobulate-cli/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── main.rs
    │       └── commands/
    │           ├── mod.rs
    │           ├── sync.rs
    │           ├── check.rs
    │           ├── validate.rs
    │           └── bootstrap.rs
    ├── combobulate-core/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── config.rs
    │       ├── resolution.rs
    │       ├── planning.rs
    │       ├── drift.rs
    │       └── error.rs
    ├── combobulate-permissions/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── action.rs
    │       ├── scope.rs
    │       ├── grant.rs
    │       └── eval.rs
    ├── combobulate-transport/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── source.rs
    │       ├── credentials.rs
    │       └── upstream.rs
    ├── combobulate-bootstrap/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── manifest.rs
    │       ├── resolution.rs
    │       └── flags.rs
    └── combobulate-python/
        ├── Cargo.toml
        ├── pyproject.toml
        └── src/
            └── lib.rs
```

### Component Details

#### 1. Workspace Root — `Cargo.toml`

Defines the workspace with all member crates and shared dependency versions.

```toml
[workspace]
members = [
    "crates/combobulate-cli",
    "crates/combobulate-core",
    "crates/combobulate-permissions",
    "crates/combobulate-transport",
    "crates/combobulate-bootstrap",
    "crates/combobulate-python",
]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"


[workspace.dependencies]
anyhow = "1.0"
clap = { version = "4.5", features = ["derive"] }
pyo3 = { version = "0.23", features = ["abi3-py310"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.43", features = ["full"] }
tracing = "0.1"
thiserror = "2.0"
url = { version = "2.5", features = ["serde"] }
```

**Design decisions:**

- `resolver = "2"` is required for edition 2021 workspaces.
- `workspace.package` shares version/edition/license across all crates.
- `thiserror` included for ergonomic error type derivation in core.
- `url` included for upstream source URL parsing.
- Versions specify major.minor for reproducibility without being overly restrictive.

#### 2. Rust Toolchain

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```

**Design decisions:**

- `channel = "stable"` tracks the latest stable Rust release. The minimum supported version
  is enforced via `` in workspace package metadata.
- No `targets` key is specified, so all supported platforms are available (Req 15.20).
- The `rustfmt` and `clippy` components are included for code quality enforcement.

#### 3. Code Formatting — `rustfmt.toml`

```toml
edition = "2021"
```

No `max_width` override per Requirement 1.4. The default of 100 applies.

#### 4. Lint Configuration — `clippy.toml`

```toml
too-many-arguments-threshold = 8
```

Satisfies Requirement 1.5 (at least one lint rule).

#### 5. CLI Crate — `crates/combobulate-cli/`

**Cargo.toml:**

```toml
[package]
name = "combobulate"
version.workspace = true
edition.workspace = true
license.workspace = true

[[bin]]
name = "combobulate"
path = "src/main.rs"

[dependencies]
combobulate-core = { path = "../combobulate-core" }
combobulate-permissions = { path = "../combobulate-permissions" }
combobulate-transport = { path = "../combobulate-transport" }
combobulate-bootstrap = { path = "../combobulate-bootstrap" }
anyhow = { workspace = true }
clap = { workspace = true }
tokio = { workspace = true }
tracing = { workspace = true }
```

**`src/main.rs`** — Entry point with clap derive-based CLI:

- Defines a `Cli` struct with `#[derive(Parser)]`
- Defines a `Commands` enum with variants: `Sync`, `Check`, `Validate`, `Bootstrap`
- Main function matches on the command and dispatches to `commands::*` module functions
- Without arguments, clap automatically shows usage (satisfying Req 2.6)

**`src/commands/mod.rs`** — Re-exports subcommand modules.

**`src/commands/{sync,check,validate,bootstrap}.rs`** — Each contains a `pub fn run() -> anyhow::Result<()>` that returns `Ok(())` as a stub. No `todo!()` in the initial scaffold for these — they succeed silently to satisfy Req 2.7 (exits without panicking).

**Design decision:** The package name is `combobulate` (not `combobulate-cli`) so the binary produced is named `combobulate`, satisfying Req 8.9. The directory is still `crates/combobulate-cli/` per the naming convention.

#### 6. Core Crate — `crates/combobulate-core/`

**Cargo.toml:**

```toml
[package]
name = "combobulate-core"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
url = { workspace = true }
```

**Module structure:**

- **`src/lib.rs`** — Re-exports public types and traits consumed by downstream crates. Declares modules: `config`, `resolution`, `planning`, `drift`, `error`.
- **`src/error.rs`** — `CombobulateError` enum using `#[derive(thiserror::Error)]`. Implements `std::error::Error` + `Send` + `Sync` automatically via thiserror. Variants: `Resolution`, `Planning`, `Drift`, `Config`, `Io`.
- **`src/config.rs`** — `Configuration` struct with `#[derive(Debug, Clone, Serialize, Deserialize)]`. Contains placeholder fields (e.g., `name: String`, `version: String`).
- **`src/resolution.rs`** — `pub fn resolve(_config: &Configuration) -> Result<Vec<String>, CombobulateError>` with `todo!()` body.
- **`src/planning.rs`** — `pub fn plan(_config: &Configuration) -> Result<Vec<String>, CombobulateError>` with `todo!()` body.
- **`src/drift.rs`** — `pub fn detect(_config: &Configuration) -> Result<Vec<String>, CombobulateError>` with `todo!()` body.

**Design decision:** Core has zero workspace-internal dependencies (Req 3.7). Error types use `thiserror` for automatic `Error + Send + Sync` derivation rather than manual impls.

#### 7. Permissions Crate — `crates/combobulate-permissions/`

The permissions crate is purely a rule evaluation engine. It defines the permission primitives (actions, scopes, grants) and provides an evaluator that determines whether a requested action on a given scope is allowed or denied by a set of grants. It has no knowledge of where upstreams come from, how to connect to them, or how credentials are obtained.

**Cargo.toml:**

```toml
[package]
name = "combobulate-permissions"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
combobulate-core = { path = "../combobulate-core" }
serde = { workspace = true }
```

**Module structure:**

- **`src/lib.rs`** — Re-exports public types and the evaluator function. Declares modules: `action`, `scope`, `grant`, `eval`.
- **`src/action.rs`** — `PermissionAction` enum with variants `Read`, `Suggest`, `Enforce`, `Supply`, `Override`. Derives `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize`. The ordering represents increasing privilege — `Read` is least privileged, `Override` is most.
- **`src/scope.rs`** — `PermissionScope` enum with variants `Category { name: String }`, `Path { pattern: String }`, `Key { key: String }`. Derives `Debug, Clone, PartialEq, Eq, Serialize, Deserialize`.
- **`src/grant.rs`** — `PermissionGrant` struct with fields `action: PermissionAction`, `scope: PermissionScope`, `deny: bool`. Derives `Debug, Clone, Serialize, Deserialize`.
- **`src/eval.rs`** — The evaluator module. Contains `pub fn is_allowed(grants: &[PermissionGrant], action: PermissionAction, scope: &PermissionScope) -> bool` with `todo!()` body. This is the single entry point for permission checks — callers supply a set of grants and ask "is this action on this scope permitted?"

**Design decisions:**

- No `url` dependency — the permissions crate has no need for URL types now that transport concerns are separated.
- The evaluator function signature is intentionally simple: grants in, question in, boolean out. More complex evaluation (e.g., scope pattern matching, action hierarchy comparisons) will be implemented internally but exposed through this narrow API.
- Deny rules take precedence over allow rules in evaluation (explicit deny wins). This policy is encoded in `eval.rs`.
- The crate does NOT own `UpstreamConfig`, `UpstreamSource`, or `CredentialSource` — those are transport concerns.

#### 8. Transport Crate — `crates/combobulate-transport/`

The transport crate owns all concerns related to upstream sources: where they come from, how to connect to them, and how credentials are resolved. It associates upstream sources with the permission grants that the consumer has given them.

**Cargo.toml:**

```toml
[package]
name = "combobulate-transport"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
combobulate-core = { path = "../combobulate-core" }
combobulate-permissions = { path = "../combobulate-permissions" }
serde = { workspace = true }
url = { workspace = true }
```

**Module structure:**

- **`src/lib.rs`** — Re-exports public types. Declares modules: `source`, `credentials`, `upstream`.
- **`src/source.rs`** — `UpstreamSource` enum with variants `GitHttps { url: Url }` and `LocalPath { path: PathBuf }`. Derives `Debug, Clone, Serialize, Deserialize`. Represents the transport mechanism for reaching an upstream.
- **`src/credentials.rs`** — `CredentialSource` enum with variant `Environment { variable: String }`. Derives `Debug, Clone, Serialize, Deserialize`. No secrets stored in config — only a reference to where they can be found at runtime.
- **`src/upstream.rs`** — `UpstreamConfig` struct with fields `source: UpstreamSource`, `grants: Vec<PermissionGrant>`, `credentials: Option<CredentialSource>`. Derives `Debug, Clone, Serialize, Deserialize`. This is the complete definition of an upstream: where it lives, what it's allowed to do, and how to authenticate.

**Design decisions:**

- The transport crate depends on `combobulate-permissions` because `UpstreamConfig` includes `Vec<PermissionGrant>` — the grants the consumer assigns to that upstream. This is a natural composition: "this source has these permissions."
- `url` dependency lives here (not in permissions) because URL parsing is a transport concern.
- Credentials are deliberately simple in the scaffold (environment variables only). The type is extensible for future credential backends (keyrings, token files, OAuth flows).
- The transport crate does NOT evaluate permissions — it just carries the grant data. Evaluation happens in `combobulate-permissions::eval`.

#### 9. Bootstrap Crate — `crates/combobulate-bootstrap/`

**Cargo.toml:**

```toml
[package]
name = "combobulate-bootstrap"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
combobulate-core = { path = "../combobulate-core" }
serde = { workspace = true }
serde_json = { workspace = true }
```

**Module structure:**

- **`src/lib.rs`** — Re-exports public types. Declares modules: `manifest`, `resolution`, `flags`.
- **`src/manifest.rs`** — `Manifest` struct with `#[derive(Debug, Clone, Serialize, Deserialize)]`. Contains `entries: Vec<ManifestEntry>`. `ManifestEntry` struct with `name`, `requires`, `conflicts` fields. `pub fn parse(json: &str) -> Result<Manifest, CombobulateError>` with `todo!()` body.
- **`src/resolution.rs`** — `pub fn resolve_requirements(manifest: &Manifest) -> Result<Vec<String>, CombobulateError>` with `todo!()` body.
- **`src/flags.rs`** — `FeatureFlag` struct with `name: String` and `enabled: bool`.

#### 10. Python Crate — `crates/combobulate-python/`

**Cargo.toml:**

```toml
[package]
name = "combobulate-python"
version.workspace = true
edition.workspace = true
license.workspace = true

[lib]
crate-type = ["cdylib"]

[dependencies]
combobulate-core = { path = "../combobulate-core" }
pyo3 = { workspace = true }
```

**`src/lib.rs`:**

```rust
use pyo3::prelude::*;

/// Returns the version string of combobulate.
#[pyfunction]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[pymodule]
fn combobulate_python(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    Ok(())
}
```

**Crate-level `pyproject.toml`** (at `crates/combobulate-python/pyproject.toml`):

```toml
[build-system]
requires = ["maturin>=1.7,<2"]
build-backend = "maturin"

[project]
name = "combobulate"
requires-python = ">=3.10"
dynamic = ["version"]

[tool.maturin]
features = ["pyo3/abi3-py310"]
module-name = "combobulate._native"
```

**Design decisions:**

- The PyO3 `abi3-py310` feature enables the stable ABI, producing a single wheel per platform covering all CPython versions from 3.10+.
- The module name `combobulate._native` places the native extension as a private submodule of the `combobulate` Python package, following maturin mixed-project conventions.
- The crate-level pyproject.toml is required by maturin for build configuration.

#### 11. Root `pyproject.toml`

```toml
[project]
name = "combobulate"
version = "0.1.0"
description = "Governance and configuration management for development environments"
requires-python = ">=3.10"

[build-system]
requires = ["maturin>=1.7,<2"]
build-backend = "maturin"

[tool.maturin]
manifest-path = "crates/combobulate-python/Cargo.toml"
module-name = "combobulate._native"

[dependency-groups]
dev = [
    "ruff>=0.8",
    "ty>=0.0.1a1",
    "pytest>=8.0",
    "maturin>=1.7",
]

[tool.ruff]
line-length = 120
target-version = "py310"

[tool.ruff.lint]
select = ["E", "F", "W", "I", "UP", "B", "SIM"]

[tool.ruff.format]
line-length = 120

[tool.ty]
python-version = "3.10"

[tool.uv]
dev-dependencies = [
    "ruff>=0.8",
    "ty>=0.0.1a1",
    "pytest>=8.0",
    "maturin>=1.7",
]
```

**Design decisions:**

- `line-length = 120` in both `[tool.ruff]` and `[tool.ruff.format]` per Requirements 13.10/13.11.
- `[tool.ty]` section present per Req 13.7. Configured with `python-version = "3.10"` for consistency.
- Dev dependencies declared in both `[dependency-groups]` (PEP 735) and `[tool.uv]` for compatibility.
- `[tool.maturin]` points to the Python crate's `Cargo.toml`.

#### 12. Pre-Commit Hooks — `.pre-commit-hooks.yaml`

```yaml
- id: combobulate-check
  name: Combobulate configuration check
  entry: combobulate check
  language: system
  types: [file]
  pass_filenames: false

- id: combobulate-validate
  name: Combobulate manifest validation
  entry: combobulate-validate
  language: python
  types: [file]
  pass_filenames: true
```

**Design decisions:**

- Two hooks as required: one `language: system` (invokes the compiled binary) and one `language: python` (invokes a console-script endpoint from the Python package).
- The python-language hook entry (`combobulate-validate`) corresponds to a console-script that will be defined in the Python package's entry points when real logic is added.
- All required fields present: `id`, `name`, `entry`, `language`, `types`, `pass_filenames`.

#### 13. IDE Settings — `.vscode/settings.json`

```json
{
  "editor.formatOnSave": true,
  "editor.insertSpaces": true,
  "editor.trimAutoWhitespace": true,
  "files.trimTrailingWhitespace": true,
  "files.insertFinalNewline": true,
  "editor.rulers": [120],
  "editor.wordWrapColumn": 120,
  "[python]": {
    "editor.defaultFormatter": "charliermarsh.ruff",
    "editor.codeActionsOnSave": {
      "source.organizeImports": "explicit",
      "source.fixAll": "explicit"
    }
  },
  "[toml]": {
    "editor.tabSize": 2,
    "editor.insertSpaces": true
  },
  "[json]": {
    "editor.tabSize": 2,
    "editor.insertSpaces": true
  },
  "[jsonc]": {
    "editor.tabSize": 2,
    "editor.insertSpaces": true
  },
  "[yaml]": {
    "editor.defaultFormatter": "redhat.vscode-yaml",
    "editor.tabSize": 2,
    "editor.insertSpaces": true
  },
  "[markdown]": {
    "editor.wordWrap": "wordWrapColumn",
    "editor.wordWrapColumn": 120,
    "rewrap.wrappingColumn": 120
  },
  "files.exclude": {
    "target": true,
    ".venv": true,
    "__pycache__": true,
    ".ruff_cache": true,
    ".pytest_cache": true,
    ".mypy_cache": true
  },
  "files.watcherExclude": {
    "target/**": true,
    ".venv/**": true,
    "__pycache__/**": true,
    ".ruff_cache/**": true
  },
  "rewrap.wrappingColumn": 120
}
```

**Design decisions:**

- No user-specific preferences (no fonts, themes, window layout) per Req 14.16.
- `redhat.vscode-yaml` as YAML formatter — the de facto standard VS Code YAML formatter extension.
- `rewrap.wrappingColumn` for prose wrapping at 120 chars.
- File exclusions cover Rust build artifacts (`target`), Python virtual env (`.venv`), and various caches.

#### 14. README

The README serves as the project landing page with the hero banner image.

Structure:

- Banner image at top: `![Combobulate](assets/images/banner.jpg)`
- One-paragraph description of what combobulate does
- Installation section (placeholder)
- Quick start section (placeholder)
- License

The banner image lives at `assets/images/banner.jpg` referenced via relative path
so it renders on GitHub, GitLab, and local markdown viewers.

## Data Models

### Core Configuration Types

```rust
// combobulate-core/src/config.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    pub name: String,
    pub version: String,
    pub upstreams: Vec<UpstreamDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamDefinition {
    pub source: String,
    pub grants: Vec<String>,
}
```

### Error Types

```rust
// combobulate-core/src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum CombobulateError {
    #[error("resolution error: {0}")]
    Resolution(String),
    #[error("planning error: {0}")]
    Planning(String),
    #[error("drift detection error: {0}")]
    Drift(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
```

### Permission Types

```rust
// combobulate-permissions/src/action.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PermissionAction {
    Read,
    Suggest,
    Enforce,
    Supply,
    Override,
}

// combobulate-permissions/src/scope.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionScope {
    Category { name: String },
    Path { pattern: String },
    Key { key: String },
}

// combobulate-permissions/src/grant.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub action: PermissionAction,
    pub scope: PermissionScope,
    pub deny: bool,
}

// combobulate-permissions/src/eval.rs
pub fn is_allowed(
    grants: &[PermissionGrant],
    action: PermissionAction,
    scope: &PermissionScope,
) -> bool {
    todo!()
}
```

### Transport Types

```rust
// combobulate-transport/src/source.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpstreamSource {
    GitHttps { url: url::Url },
    LocalPath { path: std::path::PathBuf },
}

// combobulate-transport/src/credentials.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CredentialSource {
    Environment { variable: String },
}

// combobulate-transport/src/upstream.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamConfig {
    pub source: UpstreamSource,
    pub grants: Vec<PermissionGrant>,
    pub credentials: Option<CredentialSource>,
}
```

### Bootstrap Types

```rust
// combobulate-bootstrap/src/manifest.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub entries: Vec<ManifestEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub name: String,
    pub requires: Vec<String>,
    pub conflicts: Vec<String>,
}

// combobulate-bootstrap/src/flags.rs
#[derive(Debug, Clone)]
pub struct FeatureFlag {
    pub name: String,
    pub enabled: bool,
}
```

## Error Handling

Since this is a scaffolding phase, error handling is minimal but structurally correct:

1. **CLI layer** — Uses `anyhow::Result` for top-level error propagation. Clap handles argument parsing errors and displays them to the user.
2. **Domain crates** — Use `CombobulateError` from core. Stub functions that use `todo!()` will panic if called, but the CLI stubs return `Ok(())` directly so no panics occur during normal execution.
3. **Python bindings** — PyO3 automatically converts Rust errors into Python exceptions. The stub `version()` function cannot fail.

**Error display contract:** The CLI owns formatting. Domain crates return typed errors; the CLI formats them for the terminal. This separation is established structurally even though stubs don't exercise it.

## Testing Strategy

### PBT Applicability Assessment

Property-based testing is **NOT appropriate** for this feature. The project-setup spec is purely scaffolding — creating configuration files, directory structures, and stub type definitions. There is:

- No algorithmic logic to vary inputs over
- No data transformations or parsers with meaningful input spaces
- No universal properties to verify across random inputs

All "code" in this phase is either configuration (deterministic, static) or stubs (`todo!()` / `Ok(())`).

### Appropriate Testing Approach

**Build verification (smoke tests):**

- `cargo build --workspace` compiles without errors
- `cargo clippy --workspace` produces no warnings
- `cargo fmt --check` passes
- `cargo test --workspace` passes (no tests yet, but the harness runs)
- The CLI binary executes without arguments and displays usage
- The CLI binary executes each subcommand and exits cleanly (code 0)

**Python toolchain verification:**

- `uv sync` succeeds
- `ruff check .` passes
- `ruff format --check .` passes
- `ty check .` passes (once Python source exists)
- `maturin develop` compiles the Python extension (when a Python environment is available)

**Configuration validation:**

- `.pre-commit-hooks.yaml` is valid YAML
- `.vscode/settings.json` is valid JSON
- All `Cargo.toml` files are valid (verified implicitly by `cargo build`)
- `pyproject.toml` files are valid (verified implicitly by `uv sync`)

### What Is NOT Tested

- Runtime behavior (all domain logic is stubs)
- Cross-platform compilation (verified in CI, not locally)
- Python wheel building for all platform targets (CI concern)

## Notes

### Stub vs. Complete

| Category                   | Status                | Notes                                                                      |
| -------------------------- | --------------------- | -------------------------------------------------------------------------- |
| Root config files          | **Complete**          | Cargo.toml, rust-toolchain.toml, rustfmt.toml, clippy.toml, pyproject.toml |
| IDE settings               | **Complete**          | .vscode/settings.json fully configured                                     |
| Pre-commit hooks           | **Complete**          | .pre-commit-hooks.yaml with both hooks                                     |
| Crate Cargo.toml files     | **Complete**          | All metadata and dependencies declared                                     |
| Rust source (CLI dispatch) | **Functional stub**   | Commands exist, accept args, return Ok(())                                 |
| Rust source (domain logic) | **Stub with todo!()** | Function signatures defined, bodies panic                                  |
| Rust types & enums         | **Complete**          | Structs/enums defined with correct derives                                 |
| Python bindings            | **Functional stub**   | One working function (`version()`)                                         |

### Platform Considerations

- No `#[cfg(target_os = ...)]` blocks in scaffold code — all stubs are platform-neutral.
- PyO3 `abi3-py310` enables stable ABI for single-wheel-per-platform distribution.
- `rust-toolchain.toml` does NOT specify targets, allowing all platforms.
- `Cargo.toml` does NOT set a default target.
