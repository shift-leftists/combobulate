---
inclusion: always
---
# Combobulate

## What It Is

Combobulate is a development governance and configuration management tool built around Shift Left and
Developer Experience (DevEx) principles. It manages the lifecycle of development environment
configuration — steering files, hooks, skills, MCP server configs, and agent configurations — across
repositories that consume from shared upstream sources.

It is Rust-native with Python bindings for pre-commit and prek integration. It is IDE-agnostic and
harness-agnostic: it works with zero configured harnesses (plain IDE configurations), one, or many
simultaneously. It supports Kiro, Cursor, Copilot, and generic agent systems, but does not require any
harness to be present or configured to function.

## What It Does

### Bootstrap

Initialize the combobulate layer for an existing project. Bootstrap does not scaffold or create the
project itself — the project already exists, with whatever code and structure it has. Bootstrap
establishes the project’s relationship with its upstreams: it discovers what is available from a remote
manifest (JSON, fetched via URL), records the user’s selections in the consumer configuration, and
performs the first sync. Bootstrap manifests are comprehensive — they describe a wide range of project
types and configurations in a single document. Users opt in to specific capabilities by selecting tags at
bootstrap time. The tag system enables a single manifest to serve many project shapes (Python backend,
TypeScript frontend, Rust library, monorepo, etc.) without requiring separate manifests per project type.

Tag-driven bootstrap includes full dependency and conflict resolution via tag rules: selecting one tag may
require others, and conflicting selections are rejected with a clear explanation. This is analogous to
package manager dependency resolution, but applied to development configuration concepts rather than
software packages.

### Sync

Pull configuration assets from trust repositories into the consuming project. Trust repositories may be
public or private, accessed via git+https or local paths. Each upstream operates under a trust level (read,
suggest, enforce) that controls what it can do to the consuming project. Cooldowns can be configured
per-upstream to control synchronization frequency and prevent excessive polling.

### Check

Detect drift between the project’s current configuration state and what its upstreams declare it should be.
Check is an ensure-style assessment: expected state is recomputed from configuration and upstream
declarations on every run and compared live against the project — nothing tracks what was previously
applied. Beyond divergence, check surfaces divestment early: managed content the current resolution no
longer produces, and upstream-deprecated assets, are reported as “will be divested” warnings before any
removal happens. Reports without modifying anything. Designed for use in CI and pre-commit hooks to gate
on configuration compliance.

### Validate

Verify that the project’s configuration is internally consistent — no conflicting requirements, no
malformed assets, no broken constraints between adopted configurations.

### Divest

Remove adopted configurations cleanly. Divestment is a first-class operation, not an afterthought.
Configurations that were adopted can be fully removed with awareness of what depends on them, what
conflicts are resolved by their removal, and what state the project should return to.

## Key Concepts

- **Shift Left / DevEx** — Governance catches configuration issues early in the development cycle,
  before they reach CI or production. The tool prioritizes developer experience by making compliance
  automatic and frictionless rather than manual and burdensome.
- **IDE-Agnostic** — Works with any IDE or no IDE at all. Manages editor configurations (VS Code, Kiro,
  etc.) as assets without requiring a specific editor to operate.
- **Harness-Agnostic** — Supports zero, one, or many agent harnesses simultaneously. A project with no
  configured harness still benefits from combobulate’s configuration governance. A project with multiple
  harnesses (Kiro for some developers, Copilot for others) can manage all of them from the same upstream.
- **Trust Levels** — Graduated permissions (read, suggest, enforce) controlling what an upstream can
  distribute or require of a consuming project.
- **Constraints, Requirements, and Conflicts** — Full resolution semantics between configuration
  concepts. Selecting a tag may require others; tags may conflict; the system resolves or rejects
  with clear diagnostics.
- **Cooldowns** — Per-upstream rate limiting for synchronization to avoid excessive polling of remote
  sources.
- **Tag-Driven Bootstrap** — Comprehensive manifests that serve many project types through opt-in tag
  selection with dependency/conflict resolution, rather than requiring one manifest per project shape.
- **Assets** — Any distributable configuration artifact: steering files, hook definitions, skills, MCP
  server configurations, or agent configurations.
- **Drift** — Divergence between a project’s current configuration and the expected state defined by its
  upstreams. Detected by check, resolved by sync.
- **Divestment** — The clean removal of adopted configurations with full awareness of dependency
  implications and resulting project state.
- **Content Transformation** — Upstreams author assets in human-friendly formats (YAML with
  comments, annotated TOML) that are transformed to machine-canonical output formats (ordered
  JSON, preference-respecting TOML) during planning. The source format is for authors; the
  output format is for consumers and diffing.

## Architecture Principles

- **Immutable pipeline** — Each phase (resolution, selection, planning) produces a frozen result
  consumed by the next. No phase both reads and writes. The plan that gets reported is
  byte-for-byte the plan that gets applied.
- **Idempotent operations** — Running sync twice with no upstream changes produces zero writes on
  the second run. No timestamps, no spurious diffs.
- **Atomic failure** — A single invalid asset or unresolvable conflict means zero writes happen.
  Failures are collected and reported in full, never partially applied.
- **Content-kind dispatch** — The pipeline dispatches on declared content properties (source
  format, output format, application mode) rather than on asset type. Assets may be authored in
  one format (e.g., YAML with comments) and emitted in another (e.g., canonical JSON with
  deterministic key ordering). Application modes include overwrite, patch, and mutation.
  Adding a new asset type requires no pipeline changes — only declaring its content properties.
- **Plan/apply separation** — Planning is read-only and produces a complete description of what
  would change. Sync, check, and dry-run all consume the same plan object — they differ only in
  what they do with it.
- **No secrets in state** — Twelve-Factor config: credentials are sourced from the environment at the
  moment they are needed, never persisted in configuration or plan objects.

## What It Is Not

- Not a code formatter or linter.
- Not a package manager.
- Not a build system.
- Not a CI/CD pipeline.
