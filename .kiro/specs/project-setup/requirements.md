# Requirements Document

## Introduction

Combobulate is a development tool focused on governance and configuration management. It provides bootstrapping and synchronization against official upstreams as well as other public and private repositories under granular permission models. Adopted configurations can be divested as well as adopted, and full constraints, requirements, and conflicts are supported between concepts. Cooldowns can be configured for specific upstreams to control synchronization frequency and avoid excessive polling. It supports multiple IDE and agent harnesses (Kiro, Cursor, Copilot, and generic agent systems) and provides pre-commit hook integration for enforcement. This spec covers initial project scaffolding — establishing a compilable multi-crate Rust workspace with the architecture to support these capabilities, containing only stub implementations.

## Glossary

- **Asset**: Any distributable configuration artifact — steering files, hook definitions, skills, MCP server configurations, or agent configurations.
- **Bootstrap_Manifest**: A JSON file fetched from a remote URL that declares what configurations to enable, with requirements and conflicts between features.
- **Bootstrap_Crate**: The `combobulate-bootstrap` crate — bootstrap manifest parsing, requirements/conflicts resolution, and feature flag handling.
- **Cargo_Lock**: The `Cargo.lock` file at the repository root — lockfile for reproducible Rust dependency resolution.
- **CLI_Crate**: The `combobulate-cli` crate — the binary entry point responsible for subcommand dispatch, terminal output, progress display, and error formatting.
- **Clippy_Config**: The `clippy.toml` file at the repository root — defines Rust lint configuration for the workspace.
- **Core_Crate**: The `combobulate-core` crate — resolution logic, sync planning, drift detection, configuration types, and shared domain error types.
- **Crate**: A Rust compilation unit within the workspace, located under the `crates/` directory.
- **Deep_Module**: An architectural principle where each crate provides significant functionality behind a narrow interface, avoiding trivial wrapper crates.
- **Drift**: Divergence between a project's current configuration state and the expected state defined by upstream repositories.
- **File_Layout**: The arrangement of files and directories at the repository root and within `crates/`, following conventions from the reference architectures.
- **Harness**: Any IDE or agent system (Kiro, Cursor, Copilot, etc.) that combobulate can distribute configuration for.
- **Permission**: A grant or denial specifying what actions an upstream is allowed to perform on what scopes within a consumer's configuration.
- **PermissionAction**: The type of operation an upstream is allowed to perform — read, suggest, enforce, supply, or override.
- **PermissionGrant**: A concrete permission entry tying an action to a scope, optionally with conditions.
- **PermissionScope**: The target of a permission — a category (formatting, linting, dependencies, security), a path pattern, or a specific key.
- **Permissions_Crate**: The `combobulate-permissions` crate — permission rule evaluation, grant resolution, and deny semantics.
- **Pre_Commit_Config**: The `.pre-commit-config.yaml` file — the project's own pre-commit/prek configuration declaring which hook repositories to use.
- **Pre_Commit_Hooks**: The `.pre-commit-hooks.yaml` file — the hook definitions file that declares hooks this repository provides to consuming projects via pre-commit or prek.
- **Python_Crate**: The `combobulate-python` crate — PyO3/maturin-based Python bindings exposing core functionality to Python consumers and pre-commit hooks.
- **Reference_Architecture**: The set of conventions observed across uv (astral-sh/uv), typst (typst/typst), and ruff (astral-sh/ruff) that inform combobulate's workspace design.
- **ruff**: The Python linter and formatter (astral-sh/ruff) enforced on all Python source files in the workspace.
- **Rustfmt_Config**: The `rustfmt.toml` file at the repository root — defines Rust code formatting rules for the workspace.
- **Toolchain_Config**: The `rust-toolchain.toml` file at the repository root — pins the Rust toolchain version for the workspace.
- **Target_Platform**: A combination of CPU architecture, operating system, and libc variant that combobulate SHALL compile for. Supported architectures: x86_64, i686, aarch64, armv7l, s390x, ppc64le. Supported operating systems: Linux (manylinux glibc, musllinux musl), Windows, macOS. Not all combinations apply — see Requirement 15 for the specific matrix.
- **Transport_Crate**: The `combobulate-transport` crate — upstream source types, credential handling, and upstream configuration that associates sources with permission grants.
- **Upstream**: A remote (private or public) or local source of configuration assets. An upstream has no inherent authority — it is granted specific permissions by the consumer.
- **UpstreamConfig**: The configuration for a single upstream source, including its location and the set of permissions granted to it.
- **ty**: The Python type checker (astral-sh/ty) enforced on all Python source files in the workspace.
- **uv**: The Python package manager and environment tool (astral-sh/uv) used for Python dependency management, virtual environment creation, and script execution in the workspace.
- **UV_Lock**: The `uv.lock` file at the repository root — lockfile for reproducible Python dependency resolution.
- **Workspace**: A Cargo workspace — a root `Cargo.toml` with `[workspace]` that groups multiple crates sharing a single `Cargo.lock` and target directory.
- **Workspace_Cargo**: The root `Cargo.toml` — the workspace-level Cargo manifest defining workspace members and shared dependencies.
- **Workspace_PyProject**: The root `pyproject.toml` — the workspace-level Python project configuration defining uv metadata, ruff/ty configuration, and dev dependencies.
- **Workspace_Settings**: A `.vscode/settings.json` (or `.kiro/settings.json` equivalent) file committed to the repository that defines IDE-level defaults for all contributors working in VS Code or Kiro (which is VS Code-based).

## Requirements

### Requirement 1: Workspace Root Configuration

**User Story:** As a developer, I want the project structured as a Cargo workspace with standard tooling configuration, so that all crates share a lockfile, build cache, and consistent formatting and linting rules.

#### Acceptance Criteria

1. THE Workspace_Cargo SHALL define a `[workspace]` section whose `members` list includes exactly six crates: `crates/combobulate-cli`, `crates/combobulate-core`, `crates/combobulate-permissions`, `crates/combobulate-transport`, `crates/combobulate-bootstrap`, and `crates/combobulate-python`.
2. THE Workspace_Cargo SHALL declare shared external dependencies in `[workspace.dependencies]` with exact version specifications.
3. THE Workspace SHALL include a Cargo_Lock tracked in version control.
4. THE Rustfmt_Config SHALL specify `edition = "2021"` with no `max_width` override.
5. THE Clippy_Config SHALL contain at least one lint configuration rule.
6. WHEN `cargo build --workspace` is run from the repository root, THE Workspace SHALL compile all member crates without errors.

### Requirement 2: CLI Crate

**User Story:** As a developer, I want the binary entry point in its own crate with subcommand structure, so that terminal interaction is separated from domain logic.

#### Acceptance Criteria

1. THE CLI_Crate SHALL contain a binary entry point (`main.rs`) using clap for argument parsing.
2. THE CLI_Crate SHALL define four subcommands: `sync`, `check`, `validate`, and `bootstrap`.
3. THE CLI_Crate SHALL declare dependencies on Core_Crate, Permissions_Crate, Transport_Crate, and Bootstrap_Crate.
4. THE CLI_Crate SHALL own terminal output formatting, progress indicators, and error display.
5. THE CLI_Crate SHALL NOT contain resolution logic, drift detection, permission evaluation, or manifest parsing.
6. WHEN the CLI binary is executed without arguments, THE CLI_Crate SHALL display a usage message listing available subcommands.
7. WHEN the CLI binary is executed with any defined subcommand, THE CLI_Crate SHALL exit without panicking.
8. IF the CLI binary cannot display a usage message, THEN THE CLI_Crate SHALL exit with a non-zero code and a human-readable error explanation.

### Requirement 3: Core Crate

**User Story:** As a developer, I want a core crate that owns resolution, planning, drift detection, and shared types, so that tightly coupled governance logic lives in one place behind a narrow interface.

#### Acceptance Criteria

1. THE Core_Crate SHALL define a resolution module with public function signatures for determining which assets to sync based on configuration.
2. THE Core_Crate SHALL define a planning module with public function signatures for computing a sync plan of write and update operations.
3. THE Core_Crate SHALL define a drift detection module with public function signatures for comparing current project state against expected state.
4. THE Core_Crate SHALL define configuration types with `Serialize` and `Deserialize` derives via serde.
5. THE Core_Crate SHALL define shared domain error types that implement `std::error::Error`, `Send`, and `Sync`.
6. THE Core_Crate SHALL re-export shared traits and type definitions consumed by two or more downstream crates.
7. THE Core_Crate SHALL NOT depend on any other workspace crate.

### Requirement 4: Permissions Crate

**User Story:** As a developer, I want permission rule evaluation in its own crate, so that the Grant Ladder, scope matching, and deny semantics can evolve independently from transport and sync logic.

#### Acceptance Criteria

1. THE Permissions_Crate SHALL define a permission action model with at least five graduated actions: read, suggest, enforce, supply, and override.
2. THE Permissions_Crate SHALL define a permission scope type that can target categories, path patterns, or individual keys.
3. THE Permissions_Crate SHALL define a permission grant type that associates an action with a scope, with an optional deny flag.
4. THE Permissions_Crate SHALL define an evaluator function that accepts a set of grants, a requested action, and a scope, and returns whether the action is permitted.
5. THE Permissions_Crate SHALL enforce that explicit deny rules take precedence over allow rules at every level.
6. THE Permissions_Crate SHALL depend only on Core_Crate for workspace-internal dependencies.
7. THE Permissions_Crate SHALL NOT contain upstream source types, credential handling, resolution logic, sync planning, or bootstrap manifest parsing.

### Requirement 4a: Transport Crate

**User Story:** As a developer, I want upstream source, credential, and configuration types in their own crate, so that transport concerns (where upstreams live, how to authenticate) are separated from permission evaluation and sync logic.

#### Acceptance Criteria

1. THE Transport_Crate SHALL define an upstream source type supporting git+https and local path variants.
2. THE Transport_Crate SHALL define credential handling types that source credentials from the environment without storing secrets in configuration files.
3. THE Transport_Crate SHALL define an upstream configuration type that combines a source with a set of permission grants and optional credentials.
4. THE Transport_Crate SHALL depend on Core_Crate and Permissions_Crate for workspace-internal dependencies.
5. THE Transport_Crate SHALL NOT contain permission evaluation logic, resolution logic, sync planning, or bootstrap manifest parsing.

### Requirement 5: Bootstrap Crate

**User Story:** As a developer, I want bootstrap logic in its own crate, so that manifest parsing and requirements/conflicts resolution are isolated from permissions and sync concerns.

#### Acceptance Criteria

1. THE Bootstrap_Crate SHALL define a manifest parser that accepts JSON input and returns a structured manifest type.
2. THE Bootstrap_Crate SHALL define a requirements and conflicts resolution module for evaluating compatibility between manifest entries.
3. THE Bootstrap_Crate SHALL define a flag system type for enabling and disabling features during bootstrap.
4. THE Bootstrap_Crate SHALL depend only on Core_Crate for workspace-internal dependencies.
5. THE Bootstrap_Crate SHALL NOT contain permission evaluation or drift detection logic.

### Requirement 6: Python Bindings Crate

**User Story:** As a Python developer, I want Python bindings to combobulate's core functionality, so that pre-commit hooks and Python tooling can invoke combobulate.

#### Acceptance Criteria

1. THE Python_Crate SHALL declare `crate-type = ["cdylib"]` in its `Cargo.toml`.
2. THE Python_Crate SHALL depend on pyo3 as an external dependency.
3. THE Python_Crate SHALL include a `pyproject.toml` specifying maturin as the build backend.
4. THE Python_Crate SHALL declare Python 3.10 as the minimum supported version in its `pyproject.toml`.
5. THE Python_Crate SHALL contain a `#[pymodule]` definition exposing at minimum one function.
6. THE Python_Crate SHALL depend on Core_Crate for workspace-internal types.
7. THE Python_Crate SHALL NOT contain domain logic.
8. WHEN a valid Python environment with maturin is available, THE Python_Crate SHALL compile without errors.
9. THE Workspace_PyProject SHALL declare dev dependencies including ruff, ty, and pytest via uv-compatible dependency groups.
10. THE Python_Crate SHALL pass ruff lint and format checks without violations.
11. THE Python_Crate SHALL pass ty type checking without errors.

### Requirement 7: Pre-Commit Hook Integration

**User Story:** As a team lead, I want pre-commit hooks declared in the repository, so that consuming projects can enforce configuration compliance before commits.

#### Acceptance Criteria

1. THE Workspace SHALL include a Pre_Commit_Hooks at the repository root.
2. THE Pre_Commit_Hooks SHALL contain at least two hook entries: one with `language: python` and one with `language: system`.
3. THE Pre_Commit_Hooks hook entries SHALL each declare the fields `id`, `name`, `entry`, `language`, `types`, and `pass_filenames`.
4. THE Pre_Commit_Hooks python-language hook entry SHALL declare its `entry` as a console-script endpoint provided by the Python_Crate.
5. THE Pre_Commit_Hooks system-language hook entry SHALL declare its `entry` as the `combobulate` binary name.
6. THE Pre_Commit_Hooks SHALL be syntactically valid YAML.

### Requirement 8: Deep Module Architecture

**User Story:** As a maintainer, I want the workspace to follow deep module principles, so that each crate provides meaningful functionality behind a narrow interface without proliferating trivial crates.

#### Acceptance Criteria

1. THE Workspace SHALL contain no more than six domain crates: CLI_Crate, Core_Crate, Permissions_Crate, Transport_Crate, Bootstrap_Crate, and Python_Crate.
2. IF a new crate is proposed, THEN THE Workspace SHALL add it only when it requires an independent compilation target, introduces three or more external dependencies unused by existing crates, or serves a distinct consumer outside the workspace.
3. THE Workspace SHALL NOT contain circular dependencies between crates.
4. THE Core_Crate SHALL re-export shared traits consumed by two or more workspace crates.
5. THE Workspace SHALL NOT contain any crate whose public API consists solely of re-exports or pass-through delegations to another single crate.
6. THE Workspace crates SHALL each define their own type definitions or trait declarations representing real domain responsibility.
7. THE Workspace SHALL follow a File_Layout where all domain crates reside under a top-level `crates/` directory.
8. THE Workspace crates SHALL follow the naming convention `{project}-{module}` where `{project}` is `combobulate` and `{module}` is the domain name of the crate.
9. THE CLI_Crate module name SHALL be `cli` and it SHALL produce a binary named `combobulate`.
10. THE Core_Crate module name SHALL be `core` and it SHALL produce a library crate.
11. THE Permissions_Crate module name SHALL be `permissions` and it SHALL produce a library crate.
12. THE Transport_Crate module name SHALL be `transport` and it SHALL produce a library crate.
13. THE Bootstrap_Crate module name SHALL be `bootstrap` and it SHALL produce a library crate.
14. THE Python_Crate module name SHALL be `python` and it SHALL produce a cdylib crate.
15. THE Workspace crates SHALL each reside at `crates/{project}-{module}/` within the repository.
16. THE CLI_Crate SHALL organize subcommand implementations under a `commands/` module within its `src/` directory.
17. THE Workspace SHALL NOT define a library crate at the workspace root.

### Requirement 9: Dependency Management

**User Story:** As a maintainer, I want consistent pinned dependency versions and minimal dependency footprint, so that builds are reproducible and the dependency tree stays lean.

#### Acceptance Criteria

1. THE Workspace_Cargo SHALL declare shared external dependencies in `[workspace.dependencies]` with version requirements specifying major and minor version.
2. WHEN a crate needs a dependency declared in `[workspace.dependencies]`, THE Crate SHALL reference it as `dependency = { workspace = true }`.
3. THE Workspace SHALL NOT introduce external dependencies unless required by a crate's stated domain responsibility.
4. THE Workspace crates SHALL each depend only on libraries they directly use.
5. THE Workspace SHALL include a Toolchain_Config at the repository root specifying the required Rust version.

### Requirement 10: Rust Toolchain Configuration

**User Story:** As a developer, I want the Rust toolchain version pinned explicitly, so that all contributors build with the same compiler.

#### Acceptance Criteria

1. THE Toolchain_Config SHALL specify the stable channel.
2. THE Workspace_Cargo SHALL NOT specify a rust-version field, deferring minimum version enforcement to the stable channel.
3. THE Toolchain_Config SHALL include the `rustfmt` and `clippy` components.
4. WHEN `cargo build --workspace` is run using the specified toolchain, THE Workspace SHALL compile without errors.
5. THE Toolchain_Config SHALL be recognized by rustup for automatic toolchain selection.

### Requirement 11: Repository Root File Layout

**User Story:** As a developer, I want the repository root to follow established Rust workspace conventions observed in uv, typst, and ruff, so that contributors from those ecosystems find a familiar project structure.

#### Acceptance Criteria

1. THE Workspace root SHALL contain a Workspace_Cargo with `[workspace]` configuration.
2. THE Workspace root SHALL contain a Toolchain_Config specifying the Rust toolchain version.
3. THE Workspace root SHALL contain a Rustfmt_Config defining code formatting rules.
4. THE Workspace root SHALL contain a Clippy_Config defining lint configuration.
5. THE Workspace root SHALL contain a `.gitignore` file excluding build artifacts and OS-specific files.
6. THE Workspace root SHALL contain a `README.md` describing the project purpose and usage.
7. THE Workspace root SHALL contain a `LICENSE` file or a `LICENSE-MIT` and `LICENSE-APACHE` pair.
8. THE Workspace root SHALL contain a Pre_Commit_Hooks declaring hooks for consuming projects.
9. THE Workspace root SHALL contain a Workspace_PyProject declaring the Python package metadata for the Python bindings.
10. THE Workspace root SHALL NOT contain application source files directly, except for a single workspace-level entry point file if needed.
11. THE Workspace root SHALL contain a Workspace_Settings file defining shared IDE configuration.
12. THE Workspace root SHALL contain an assets directory for static resources such as images and documentation media.

### Requirement 12: Reference Architecture Alignment

**User Story:** As a maintainer, I want the workspace architecture to draw on proven patterns from uv, typst, and ruff, so that the project benefits from their lessons on crate granularity, naming conventions, and separation of concerns.

#### Acceptance Criteria

1. THE Workspace SHALL use the naming convention `{project}-{module}` for all member crates, following the pattern used by typst and ruff.
2. THE Workspace SHALL prefer fewer deep crates over many shallow crates, following the typst model as a guideline without imposing a hard upper limit on crate count.
3. THE CLI_Crate SHALL separate argument parsing definitions from command execution logic.
4. THE Core_Crate SHALL own shared error types, configuration types, and cross-cutting traits.
5. IF a utility module is needed by only one crate, THEN THE Workspace SHALL place it within that crate rather than creating a shared utility crate.
6. IF a utility module is needed by two or more crates, THEN THE Workspace SHALL place it in Core_Crate as a submodule.
7. THE Workspace SHALL NOT create crates with `-types` or `-common` suffix names for shared types.

### Requirement 13: Python Toolchain and Quality Enforcement

**User Story:** As a developer, I want the Python side of the workspace to use uv for environment management and enforce ruff and ty for code quality, so that Python code follows the same rigor as the Rust side.

#### Acceptance Criteria

1. THE Workspace SHALL use uv as the Python package manager for environment creation, dependency resolution, and package installation.
2. THE Workspace_PyProject SHALL declare uv-compatible workspace metadata.
3. THE Workspace SHALL include a UV_Lock for reproducible Python dependency resolution.
4. THE Workspace SHALL enforce ruff as the linter and formatter for all Python source files.
5. THE Workspace_PyProject SHALL include ruff configuration defining lint and format rules.
6. THE Workspace SHALL enforce ty as the type checker for all Python source files.
7. THE Workspace_PyProject SHALL include ty configuration defining type checking rules.
8. THE Workspace SHALL use maturin as the build tool for compiling Python bindings from Rust source.
9. THE Workspace SHALL use pytest as the test framework for Python code.
10. THE Workspace_PyProject ruff configuration SHALL set the Python line length to 120 characters.
11. THE Workspace_PyProject ruff format configuration SHALL enforce a line width of 120 characters.
12. THE Workspace_PyProject ty configuration SHALL be consistent with a 120-character line width.

### Requirement 14: IDE Workspace Settings

**User Story:** As a developer using Kiro or VS Code, I want shared workspace settings committed to the repository, so that editor behavior (formatting, line length, file exclusions) is consistent across all contributors without manual configuration.

#### Acceptance Criteria

1. THE Workspace SHALL include a Workspace_Settings file at the repository root.
2. THE Workspace_Settings SHALL designate ruff as the default formatter for Python files.
3. THE Workspace_Settings SHALL enable automatic import organization and fix-all actions on save for Python files.
4. THE Workspace_Settings SHALL configure TOML, JSON, and JSONC files to use 2-space indentation with spaces.
5. THE Workspace_Settings SHALL designate a default formatter for YAML files.
6. THE Workspace_Settings SHALL enable format-on-save globally.
7. THE Workspace_Settings SHALL enforce spaces for indentation globally.
8. THE Workspace_Settings SHALL ensure all files end with a final newline.
9. THE Workspace_Settings SHALL ensure trailing whitespace is trimmed on save.
10. THE Workspace_Settings SHALL display a visible ruler at 120 characters.
11. THE Workspace_Settings SHALL configure text wrapping at 120 characters for prose-oriented files.
12. THE Workspace_Settings SHALL enable soft word wrap for markdown files.
13. THE Workspace_Settings SHALL configure markdown wrapping at 120 characters.
14. THE Workspace_Settings SHALL exclude build artifacts, virtual environments, and cache directories from the file explorer.
15. THE Workspace_Settings SHALL exclude build artifacts, virtual environments, and cache directories from file watching.
16. THE Workspace_Settings SHALL NOT contain user-specific preferences such as font family, font size, color theme, or window layout.
17. THE Workspace_Settings SHALL be valid JSON parseable by the IDE without errors.

### Requirement 15: Platform Compatibility

**User Story:** As a developer deploying to diverse environments, I want combobulate to compile and produce artifacts for a comprehensive platform matrix covering common and enterprise architectures, so that the tool works wherever development happens.

#### Acceptance Criteria

1. THE CLI_Crate SHALL compile for x86_64 on Linux, Windows, and macOS.
2. THE CLI_Crate SHALL compile for aarch64 on Linux, Windows, and macOS.
3. THE CLI_Crate SHALL compile for armv7l on Linux.
4. THE CLI_Crate SHALL compile for s390x on Linux.
5. THE CLI_Crate SHALL compile for ppc64le on Linux.
6. THE CLI_Crate SHALL NOT target Windows i686.
7. THE Python_Crate SHALL produce manylinux wheels for x86_64, i686, aarch64, armv7l, s390x, and ppc64le.
8. THE Python_Crate SHALL produce musllinux wheels for x86_64, aarch64, and armv7l.
9. THE Python_Crate SHALL produce macOS wheels for x86_64 and aarch64.
10. THE Python_Crate SHALL produce Windows wheels for x86_64.
11. THE Python_Crate SHALL NOT produce Windows i686 wheels.
12. THE Python_Crate SHALL support CPython 3.10 as the minimum version.
13. THE Python_Crate SHALL use the PyO3 stable ABI to produce a single wheel per platform that covers all supported CPython versions.
14. THE Python_Crate SHALL produce separate free-threaded wheels for CPython versions that support PEP 703.
15. IF PyO3 supports PyPy with cdylib output, THEN THE Python_Crate SHALL produce PyPy-compatible wheels.
16. THE Python_Crate SHALL NOT target GraalPy.
17. THE Workspace SHALL NOT use platform-specific APIs without conditional compilation gating.
18. IF a dependency does not support a Target_Platform, THEN THE Workspace SHALL document the limitation and provide a feature flag to exclude it.
19. THE Workspace_Cargo SHALL NOT set a restrictive target that excludes any supported Target_Platform.
20. THE Toolchain_Config SHALL NOT restrict the toolchain to a single target triple.
