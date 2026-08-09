---
inclusion: always
---
# Usage Patterns

## Pipeline Architecture

Combobulate follows a strict pipeline where each phase produces an immutable result consumed by
the next. No phase both reads and writes. This separation enables sync, check, and validate to
share the same resolution and planning logic while differing only in the final step.

```
Resolution → Selection → Filtering → Planning → Action
```

- **Resolution** discovers available assets from upstream sources.
- **Selection** computes which assets pass the consumer's configuration filter.
- **Filtering** produces a reduced asset collection containing only selected assets.
- **Planning** compares the filtered collection against the target directory and produces an
  immutable plan describing what would change.
- **Action** either applies the plan (sync), reports drift (check), or validates consistency
  (validate).

## Consumer Configuration

A consuming project declares what it wants through a configuration file at the project root. The
configuration supports:

- **Include/exclude per asset type** — select specific hooks, skills, or steering files by name.
- **Platform presets** — named starting sets appropriate for a project shape (e.g., a Python
  backend, a TypeScript frontend, a Rust library). Presets provide a base that include/exclude
  then customize.
- **Override cascade** — per-file or per-directory metadata overrides that modify how an asset is
  applied without forking the source. Resolution order: file entry (most specific) > directory
  entry (longest path first) > source metadata (fallback).

## Selection Algebra

For each asset type, the effective selection is:

```
effective = (base | include) - exclude
```

Where `base` is determined by context:
- If a platform preset is active: the preset's set for that type.
- If an explicit include list is given with no preset: empty (include is the complete set).
- If only an exclude list is given: all available assets (exclude subtracts from everything).

Exclusion always wins over inclusion at every level.

## Immutability and Idempotency

- Plans, assets, and selections are frozen value types. A plan computed and reported is the exact
  same plan that gets applied — no mutation between observation and action.
- Sync is idempotent. A second run with no upstream changes writes nothing and reports nothing.
- Check is a read-only operation that produces an exit code and stderr output. It never modifies
  the target directory.

## Atomic Failure

- Validation runs to completion before planning begins. A single invalid asset means zero writes
  happen and every failure is reported in one pass.
- Planning writes nothing. The decision of what to write is fully separated from the act of
  writing.
- Apply is the only phase that touches the filesystem, and it creates directories lazily.

## Asset Type Extensibility

Asset types are an enumeration that governs resolution, selection, serialization, and output path
computation. Adding a new asset type means:

1. Adding a variant to the asset type enum.
2. Declaring its serialization behavior (verbatim text or structured with canonical form).
3. No changes to the CLI, sync, check, or validate logic.

The pipeline dispatches on content kind (text vs. structured), not on asset type, which keeps the
number of code paths independent of the number of asset types.

## Subcommand Semantics

### sync
Resolve → validate → select → filter → plan → apply. Reports what was written. A file that
already matches is neither rewritten nor reported. A locally modified file is overwritten and
annotated in the output.

### check
Resolve → select → filter → plan → assess (ensure semantics). Check recomputes the expected
state from the consumer configuration plus upstream declarations on every run — there is no
stored record of what was previously applied (assets are often patched into consumer-owned
files, so applied-state tracking is not reliably possible and nothing depends on it). The
assessment classifies:

- **satisfied** — expected content present, assertions hold.
- **unapplied** — expected but missing or divergent; sync will apply it.
- **orphaned** — combobulate-managed content (identified by in-file markers) that the
  current resolution no longer produces; reported as a divestment candidate with an early
  warning ("will be divested") before divest removes anything.
- **deprecated** — still expected, but the upstream has scheduled removal; warned ahead of
  time, before it becomes orphaned.

Exits 0 silently when everything is satisfied. Exits 1 and prints the assessment to stderr
otherwise. Does NOT validate — that is a separate concern with its own subcommand.

### validate
Resolve → validate all assets. Reports every failure found. Exits 0 silently on success. Exits 1
with diagnostics on failure. Does not touch the target directory.

### bootstrap
Fetch manifest from URL → parse → resolve tag selections against the upstream's
declarations → evaluate tag rules (requirements, conflicts) → produce the initial
combobulate configuration. Bootstrap initializes the combobulate layer for an existing
project — it does not scaffold project code or structure. Rejects conflicting tag
selections with clear diagnostics rather than silently dropping conflicts.

### divest
Identify adopted configuration → evaluate what depends on it → report implications → remove
cleanly. Respects the same constraint/requirement/conflict system used by bootstrap, applied in
reverse.

## Trust and Upstream Interaction

- Each upstream operates under a declared trust level that bounds what it can do.
- Cooldowns prevent excessive polling of remote sources.
- Credential sourcing is environment-based — no secrets in configuration files.
- A consuming project can draw from multiple upstreams simultaneously, each with independent
  trust levels and cooldown settings.

## Exit Codes

| Code | Meaning |
|------|---------|
| 0    | Success, including "nothing to do" |
| 1    | Operational failure: validation failed, drift detected, unreadable asset, unwritable target |
| 2    | Usage error (unknown subcommand or flag) |
