# Implementation Plan: Project Setup

## Overview

Scaffold the combobulate multi-crate Rust workspace with six domain crates (cli, core, permissions, transport, bootstrap, python), Python bindings, pre-commit hooks, and IDE configuration. Several crates and root config files already exist on disk. This plan focuses on the delta: adding the new transport crate, reworking the permissions crate to be a pure rule-evaluation engine, updating workspace manifests, and cleaning up stale artifacts.

## Tasks

- [x] 1. Root configuration files
  - [x] 1.1 Create `rust-toolchain.toml` with stable channel, rustfmt and clippy components
    - _Requirements: 10.1, 10.3, 10.5_
  - [x] 1.2 Create `rustfmt.toml` with `edition = "2021"`, no `max_width` override
    - _Requirements: 1.4_
  - [x] 1.3 Create `clippy.toml` with at least one lint rule (`too-many-arguments-threshold = 8`)
    - _Requirements: 1.5_
  - [x] 1.4 Create root `pyproject.toml` with maturin build-system, uv dev deps (ruff, ty, pytest, maturin), ruff config (line-length 120, select rules), ty config, tool.maturin pointing to Python crate
    - _Requirements: 13.1, 13.2, 13.4, 13.5, 13.6, 13.7, 13.8, 13.9, 13.10, 13.11, 13.12_
  - [x] 1.5 Create `.pre-commit-hooks.yaml` with two hooks: one `language: system` (entry: `combobulate check`) and one `language: python` (entry: `combobulate-validate`), each declaring id, name, entry, language, types, pass_filenames
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5, 7.6_
  - [x] 1.6 Create `.vscode/settings.json` with format-on-save, ruff as Python formatter, import org on save, 2-space TOML/JSON/YAML indentation, rulers at 120, trailing whitespace trim, final newline, file/watcher excludes, no user-specific prefs
    - _Requirements: 14.1, 14.2, 14.3, 14.4, 14.5, 14.6, 14.7, 14.8, 14.9, 14.10, 14.11, 14.12, 14.13, 14.14, 14.15, 14.16, 14.17_
  - [x] 1.7 Create `README.md` with banner image from `assets/images/banner.jpg`, project description, placeholder sections
    - _Requirements: 11.6, 11.12_

- [x] 2. Update workspace root Cargo.toml
  - [x] 2.1 Add `crates/combobulate-transport` to the `[workspace] members` list
    - Currently missing from members array; add it alongside the existing five crates
    - _Requirements: 1.1, 9.1_

- [x] 3. Core crate (`crates/combobulate-core/`)
  - [x] 3.1 Create `Cargo.toml` with workspace version/edition/license, deps on serde, serde_json, thiserror, url (all workspace = true), zero workspace-internal deps
    - _Requirements: 3.7, 9.2_
  - [x] 3.2 Create `src/lib.rs` declaring modules (config, resolution, planning, drift, error) and re-exporting public types
    - _Requirements: 3.6_
  - [x] 3.3 Create `src/error.rs` with `CombobulateError` enum using `#[derive(thiserror::Error)]` — variants: Resolution, Planning, Drift, Config, Io(#[from] std::io::Error)
    - _Requirements: 3.5_
  - [x] 3.4 Create `src/config.rs` with `Configuration` struct deriving Debug, Clone, Serialize, Deserialize
    - _Requirements: 3.4_
  - [x] 3.5 Create `src/resolution.rs` with `pub fn resolve` stub returning `todo!()`
    - _Requirements: 3.1_
  - [x] 3.6 Create `src/planning.rs` with `pub fn plan` stub returning `todo!()`
    - _Requirements: 3.2_
  - [x] 3.7 Create `src/drift.rs` with `pub fn detect` stub returning `todo!()`
    - _Requirements: 3.3_

- [x] 4. Rework permissions crate (`crates/combobulate-permissions/`)
  - [x] 4.1 Remove stale files: delete `src/upstream.rs` and `src/credentials.rs`
    - These modules belong to the new transport crate, not the permissions evaluator
    - _Requirements: 4.7, 4.8_
  - [x] 4.2 Update `Cargo.toml`: remove `url` dependency (transport concern, not permissions)
    - Final deps: `combobulate-core` (path), `serde` (workspace)
    - _Requirements: 4.7, 9.4_
  - [x] 4.3 Create `src/eval.rs` with `pub fn is_allowed(grants: &[PermissionGrant], action: PermissionAction, scope: &PermissionScope) -> bool` stub returning `todo!()`
    - _Requirements: 4.2, 4.3, 4.4_
  - [x] 4.4 Update `src/lib.rs`: declare modules (action, scope, grant, eval), remove references to upstream/credentials modules, re-export public types including `is_allowed`
    - _Requirements: 4.7, 4.8_

- [x] 5. Create transport crate (`crates/combobulate-transport/`)
  - [x] 5.1 Create `Cargo.toml` with workspace version/edition/license, deps on `combobulate-core` (path), `combobulate-permissions` (path), `serde` (workspace), `url` (workspace)
    - _Requirements: 9.2, 9.4_
  - [x] 5.2 Create `src/lib.rs` declaring modules (source, credentials, upstream) and re-exporting public types
    - _Requirements: 4.1_
  - [x] 5.3 Create `src/source.rs` with `UpstreamSource` enum: variants `GitHttps { url: Url }` and `LocalPath { path: PathBuf }`, deriving Debug, Clone, Serialize, Deserialize
    - _Requirements: 4.1_
  - [x] 5.4 Create `src/credentials.rs` with `CredentialSource` enum: variant `Environment { variable: String }`, deriving Debug, Clone, Serialize, Deserialize
    - _Requirements: 4.6_
  - [x] 5.5 Create `src/upstream.rs` with `UpstreamConfig` struct: fields `source: UpstreamSource`, `grants: Vec<PermissionGrant>`, `credentials: Option<CredentialSource>`, deriving Debug, Clone, Serialize, Deserialize
    - _Requirements: 4.5_

- [x] 6. Update CLI crate (`crates/combobulate-cli/`)
  - [x] 6.1 Update `Cargo.toml`: add `combobulate-transport = { path = "../combobulate-transport" }` dependency
    - _Requirements: 2.3_

- [x] 7. Bootstrap crate (`crates/combobulate-bootstrap/`)
  - [x] 7.1 Create `Cargo.toml` with workspace version/edition/license, deps on combobulate-core (path), serde, serde_json (workspace)
    - _Requirements: 5.4, 9.2_
  - [x] 7.2 Create `src/lib.rs` declaring modules (manifest, resolution, flags) and re-exporting public types
    - _Requirements: 5.1_
  - [x] 7.3 Create `src/manifest.rs` with `Manifest` and `ManifestEntry` structs, `pub fn parse` stub
    - _Requirements: 5.1_
  - [x] 7.4 Create `src/resolution.rs` with `pub fn resolve_requirements` stub
    - _Requirements: 5.2_
  - [x] 7.5 Create `src/flags.rs` with `FeatureFlag` struct
    - _Requirements: 5.3_

- [x] 8. Python bindings crate (`crates/combobulate-python/`)
  - [x] 8.1 Create `Cargo.toml` with `crate-type = ["cdylib"]`, dep on combobulate-core (path), pyo3 (workspace)
    - _Requirements: 6.1, 6.2, 6.6_
  - [x] 8.2 Create crate-level `pyproject.toml` with maturin build-system, requires-python >=3.10, module-name `combobulate._native`
    - _Requirements: 6.3, 6.4_
  - [x] 8.3 Create `src/lib.rs` with `#[pymodule]` exposing a `version()` function
    - _Requirements: 6.5, 6.7_

- [x] 9. CLI crate structure (`crates/combobulate-cli/`)
  - [x] 9.1 Create `src/main.rs` with clap-derived `Cli` struct, `Commands` enum (Sync, Check, Validate, Bootstrap), dispatch to command modules
    - _Requirements: 2.1, 2.2, 2.6_
  - [x] 9.2 Create `src/commands/mod.rs` re-exporting subcommand modules
    - _Requirements: 8.15_
  - [x] 9.3 Create `src/commands/{sync,check,validate,bootstrap}.rs` each with `pub fn run() -> anyhow::Result<()>` returning Ok(())
    - _Requirements: 2.7_

- [x] 10. Cleanup stale artifacts
  - [x] 10.1 Remove the entire `crates/combobulate-trust/` directory (stale, not in workspace members)
    - This directory is an orphan from a prior refactor and is not referenced anywhere

- [x] 11. Checkpoint — Verify workspace builds
  - Ensure all tests pass, ask the user if questions arise.
  - Run `cargo build --workspace` — must compile without errors
  - Run `cargo clippy --workspace` — must produce no warnings
  - Run `cargo fmt --check` — must pass
  - _Requirements: 1.6, 10.4_

## Notes

- Tasks marked `[x]` are already complete on disk and require no changes.
- Tasks marked `[ ]` represent the remaining delta to bring the workspace in line with the reworked design.
- The permissions crate is now a pure rule-evaluation engine (action, scope, grant, eval). Transport concerns (source, credentials, upstream config) moved to the new `combobulate-transport` crate.
- The workspace now has 6 member crates — the "no more than 5" constraint has been removed per the updated design.
- No property-based tests are included because this spec is pure scaffolding with no algorithmic logic — only configuration files and stub type definitions.
- Checkpoints ensure incremental validation after structural changes.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["2.1", "4.1", "4.2", "10.1"] },
    { "id": 1, "tasks": ["4.3", "4.4", "5.1"] },
    { "id": 2, "tasks": ["5.2", "5.3", "5.4", "5.5"] },
    { "id": 3, "tasks": ["6.1"] }
  ]
}
```
