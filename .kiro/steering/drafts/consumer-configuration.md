---
inclusion: manual
---

# Draft: Consumer Configuration File Layout

## Purpose

The consumer configuration (`.combobulate.toml`) is the project's declaration of trust and
intent. It records:

1. **Who do I trust?** — which upstreams are registered.
2. **What do I want?** — which tags are selected from each upstream.
3. **What can they do?** — what permission grants each upstream has.
4. **How do I operate?** — sync behavior, harness declarations, overrides.

It does NOT duplicate what the upstream provides (asset definitions, tag rules, permission
requests). That information lives in the upstream's own `upstream.toml` and asset metadata.
The consumer config owns only trust decisions and selection — the minimum state that can't
live anywhere else.

## File Identity and Location

**Primary config file**: `.combobulate.toml` at the repository root.

Must exist for any combobulate operation except `bootstrap` (which creates it). All commands
except `bootstrap` exit with a clear error if this file is missing.

**Why TOML**: Readable, commentable, git-diff-friendly, native serde support in Rust,
established as the Rust ecosystem's configuration format.

## Schema

```toml
# .combobulate.toml
version = "1"

# ─────────────────────────────────────────────────────────────
# IDENTITY
# ─────────────────────────────────────────────────────────────

[project]
# Machine-readable identifier. Used for repo_match in upstream policies.
id = "github.com/org/my-service"

# ─────────────────────────────────────────────────────────────
# LANGUAGES
# ─────────────────────────────────────────────────────────────

[project.languages]
# Explicit declaration of languages present in this repository.
# This is NOT autodetected. It is a deliberate statement of what the
# project contains, used as context by upstreams for asset selection
# and tag matching. An upstream can condition assets on language
# declarations (e.g., "only distribute Python steering to repos that
# declare Python").
#
# Keys are language identifiers. Values are tables with optional metadata.
# A language listed here means "this repo has meaningful code in this language."

[project.languages.python]
version = "3.10"              # Minimum version (optional, informational)

[project.languages.rust]
edition = "2021"              # Edition (optional, informational)

# [project.languages.typescript]
# Uncommented if/when the project adds TypeScript.

# ─────────────────────────────────────────────────────────────
# HARNESSES
# ─────────────────────────────────────────────────────────────

[harnesses]
# Which harnesses receive output (agent defs, permission propagation).
# Only declared harnesses get files written for them.
#
# A harness is identified by product AND variant. Kiro IDE and Kiro CLI are
# separate harness entries because they have different format support — Kiro CLI
# v2 supports agent types that Kiro CLI v3 and Kiro IDE do not.
#
# `version` is the product's semver release version.
# Combobulate maps this to an internal format generation per harness variant.

[harnesses.kiro-ide]
enabled = true
version = "1.0.0"

[harnesses.kiro-cli]
enabled = true
version = "3.0.0"      # Kiro CLI v3 — shares most config with Kiro IDE
# version = "2.8.0"    # Uncomment if targeting Kiro CLI v2 (supports agent types removed in v3)

[harnesses.cursor]
enabled = true
version = "0.45.0"

[harnesses.copilot]
enabled = true
version = "2025.1.0"

# windsurf not enabled
# [harnesses.windsurf]
# enabled = true
# version = "1.0.0"

# ─────────────────────────────────────────────────────────────
# UPSTREAMS
# ─────────────────────────────────────────────────────────────

[[upstreams]]
name = "org-platform"
source = "git+https://github.com/org/platform-config.git"
ref = "v2.1.0"               # Pin to version (optional; default: default branch HEAD)

# What tags do I want from this upstream?
select = ["python", "security", "linting", "review", "all-languages"]

# What permissions do I grant this upstream?
[upstreams.grants]
linting = "enforce"
formatting = "suggest"
security = "enforce"
agents = "supply"
# NOT granting "permissions" — this upstream can only advise on external perms.

# Explicit denials (absolute, cannot be overridden by any upstream)
[[upstreams.deny]]
scope = { path = ".env*" }
reason = "Secret files are never managed by upstreams"

[[upstreams.deny]]
scope = { path = "credentials*" }

# Cooldown (optional)
[upstreams.cooldown]
interval = "7d"
bypass_on_urgent = true

# Gate behavior (optional — see Use Case: Cooldown-Gated Sync)
[upstreams.gates]
allow_blocking = false    # May this upstream's advisories block harness hooks?
fail_mode = "open"        # Gate behavior when advisory freshness is unknown

# Overrides (optional) — see "Override Cascade" section below
[upstreams.overrides.tags."python+steering"]
destination_prefix = ".kiro/steering/backend/"

[[upstreams.overrides.files]]
asset = "steering/neutral/python-style.yaml"
applications = [
    { fileMatchPattern = "src/backend/**/*.py" },
    { name = "tests", fileMatchPattern = "tests/**/*.py" },
]

[[upstreams.overrides.dirs]]
path = "vendored/"
exclude = true


[[upstreams]]
name = "security-team"
source = "git+https://github.com/org/security-baseline.git"
select = ["security", "all-languages"]

[upstreams.grants]
security = "enforce"
permissions = "enforce"   # THIS upstream can enforce external permission policies

# ─────────────────────────────────────────────────────────────
# SYNC BEHAVIOR
# ─────────────────────────────────────────────────────────────

[sync]
# Conflict handling
on_conflict = "stop"          # "stop" | "skip" | "prefer-upstream" | "prefer-local"

# Variant preference (context management; see Upstream Asset Layout: Variants)
variant = "normal"            # Ladder: light < normal < full; per-upstream and
                              # per-asset overrides refine this
variant_fallback = "nearest"  # "nearest" walks the ladder toward normal;
                              # "strict" skips the asset with a BOB240 advisory

# First-time asset acceptance (new assets from upstream matching selected tags)
auto_accept_new_assets = false  # Require confirmation for new files

# External permission propagation
auto_accept_permissions = false  # Require confirmation for permission file changes

# ─────────────────────────────────────────────────────────────
# IGNORES
# ─────────────────────────────────────────────────────────────

[ignore]
# Suppress specific advisories without adopting them
advisories = [
    { upstream = "org-platform", scope = "formatting.max-line-length" },
]

# Suppress specific assets from being synced (even if tags match)
assets = [
    { upstream = "org-platform", path = "steering/commit-conventions.md" },
]

# Suppress specific findings by BOB code + narrowest scope (see Diagnostics draft).
# Not permitted for BOB8xx security lints or BOB503 blocking advisories — those have
# their own explicit flows (allowlist edits; advisory acks).
codes = [
    { code = "BOB304", file = "pyproject.toml", path = "tool.ruff.line-length" },
]
```

## What's NOT in This File (and Why Languages ARE)

Languages are explicitly declared — never autodetected — because:

1. **Autodetection is unreliable at the boundary.** A repo with one `.py` script in `tools/`
   is not a "Python project." A repo with generated `.ts` in `dist/` is not a "TypeScript
   project." Only the owner knows what languages are meaningful.

2. **Upstreams need stable context.** An upstream's tag rules may condition asset selection on
   language declarations (e.g., `requires_language = "python"` on a Python linting steering
   file). If language presence flickered based on file detection, assets would appear and
   disappear unpredictably between syncs.

3. **Security implications.** An attacker who can add a file to the repo (via PR or
   compromised dependency) could trigger language autodetection, which could cause new
   upstream assets to be selected — effectively using file creation as a privilege escalation
   vector. Explicit declaration eliminates this.

4. **Bootstrap needs it before files exist.** At bootstrap time, the repo may be empty or
   minimal. The user declares languages as intent ("this will be a Python project") rather
   than as observation.

The consumer config deliberately excludes:

| Concern                        | Where it lives instead            | Why                                |
| ------------------------------ | --------------------------------- | ---------------------------------- |
| Asset definitions              | Upstream's `.combobulate/assets/` | Upstream owns what it provides     |
| Tag rules (requires/conflicts) | Upstream's `upstream.toml`        | Upstream owns its own constraints  |
| Permission requests            | Upstream's `upstream.toml`        | Upstream declares what it needs    |
| Asset destinations             | Upstream's asset metadata         | Defaults live with the asset       |
| Feature descriptions           | Upstream's `upstream.toml`        | Discovery info, not consumer state |

The consumer config is ONLY trust + selection + behavioral preferences. Everything else
is the upstream's responsibility to maintain. This eliminates the duplication problem:
change what "security" means at the org level → update the upstream repo → all consumers
get the change on next sync. No consumer config edits needed.

## Override Cascade

Overrides modify how an upstream asset is applied without forking its source. Three levels,
resolved **per key** (not all-or-nothing — an asset can take its destination from a tag
override and its file-match pattern from a file override):

```
file entry  >  directory entry (longest path prefix first)  >  tag expression  >  source metadata
```

### Levels

**File entries** (`[[upstreams.overrides.files]]`) target one upstream asset by its
repo-relative path within `.combobulate/assets/`:

```toml
[[upstreams.overrides.files]]
asset = "steering/neutral/python-style.yaml"
fileMatchPattern = "src/**/*.py"        # Replace the source's targeting
# destination = ".kiro/steering/py.md"  # Or pin an exact output path
# exclude = true                        # Or suppress this asset entirely
```

**Directory entries** (`[[upstreams.overrides.dirs]]`) target consumer output paths by
prefix; among matching entries, the longest path wins:

```toml
[[upstreams.overrides.dirs]]
path = "vendored/"
exclude = true                          # Nothing from this upstream applies under vendored/
```

**Tag expression entries** (`[upstreams.overrides.tags."<expr>"]`) target every asset
matching a tag expression (same expression syntax as `select`):

```toml
[upstreams.overrides.tags."python+steering"]
destination_prefix = ".kiro/steering/backend/"
```

### Overridable keys

| Key | Applies to | Effect |
| --- | --- | --- |
| `fileMatchPattern` | steering | Replace the source targeting pattern |
| `inclusion` | steering | Change inclusion mode (always/fileMatch/manual) |
| `destination` | any (file entries only) | Exact output path |
| `destination_prefix` | any | Re-root the harness adapter's computed path |
| `exclude` | any | Suppress application (equivalent to an `[ignore]` asset entry) |
| `applications` | steering (file entries only) | Split one source into N applications |
| `redactions` | text-content assets (file entries only) | Remove or replace anchored spans of upstream content (see below) |
| `variant` | any asset declaring variants | Select a Variant (ladder or named) for this scope, refining the `[sync]`/upstream default |

Grant levels are NOT overridable here — trust never moves through the override cascade.

### Variant selection

Variant preference resolves through the same cascade as everything else: file entry >
directory entry > tag expression > per-upstream `variant` > `[sync].variant` > the asset's
declared default. The ladder (`light < normal < full`) trades capability for context cost;
named harness-focused variants (e.g. `kiro-lean`) are selected explicitly and never landed
on by fallback. This is the context-management knob: a root running a context-constrained
harness can take `light` across the board and pay full context cost only for the tags
where it matters:

```toml
[[upstreams]]
catalog = "org-platform"
select = ["python", "security", "workflow"]
variant = "light"                          # Default for this upstream

[upstreams.overrides.tags."security"]
variant = "full"                           # Security steering stays complete
```

### Redactions

A redaction is a committed, consumer-recorded content deviation on a distributed
text-content asset: a span of the resolved upstream content is removed or replaced in the
applied copy, without forking the source.

```toml
[[upstreams.overrides.files]]
asset = "steering/kiro/semantic-contracts-for-kiro.md"

[[upstreams.overrides.files.redactions]]
match = "This document ships `inclusion: manual`, so it loads only when you reference it."
replace = "This copy ships `inclusion: always` for this repository."
reason = "Contracts are auto-loaded repo-wide here"

[[upstreams.overrides.files.redactions]]
match = "## Attribution"
through_end = true                 # Redact from the match to end of content
reason = "Attribution tracked in NOTICE, not in each steering file"
```

Rules:

1. **Anchored to the source, exactly once.** `match` is exact text evaluated against the
   resolved upstream artifact at plan time. Zero matches OR more than one match is a hard
   stop (BOB230 / BOB231) — **a redaction that no longer applies fails loudly**, it never
   silently degrades. Upstream changed the text? A human re-anchors or removes the
   redaction — including the happy case where upstream adopted the change and the
   redaction is now obsolete.
2. **Omit `replace` to delete the span.** `through_end = true` extends the span from the
   match to the end of the content.
3. **Expected state includes redactions.** The Ensure Assessment compares the applied file
   against `transform(source) + redactions` — a redacted file is *satisfied*, reported
   with a visible redaction annotation, never as drift. Like a Pin, a redaction records a
   decision; unlike an `[ignore]` entry, it never hides anything.
4. **Text-content assets only.** Structured assets (TOML/JSON/YAML outputs) express
   deviations through assertions and Pins; redactions exist for verbatim text (steering,
   markdown, plain-text) where there is no key to pin.
5. **Executable assets re-confirm.** A redaction touching an Executable Asset Class
   artifact changes what executes: the post-redaction artifact re-runs security lints and
   re-triggers confirmation, same as any content change.
6. **Consumer sovereignty, full visibility.** Redactions are allowed at any grant level —
   the consumer always has the final word — but they are committed, listed by
   `combobulate config show`, and visible to `check`, so an `enforce` upstream's
   maintainers can see exactly where consumers deviate.

### Splitting with `applications`

One broad upstream source can be applied several times with narrower targeting:

```toml
[[upstreams.overrides.files]]
asset = "steering/neutral/python-style.yaml"
applications = [
    { fileMatchPattern = "src/backend/**/*.py" },
    { name = "tests", fileMatchPattern = "tests/**/*.py", inclusion = "fileMatch" },
]
```

- Each entry produces one applied output of the same source content, with the entry's keys
  overriding per the cascade.
- Output naming: the first entry keeps the source's destination stem; subsequent entries
  require a `name`, appended to the stem (`python-style-tests`). Duplicate resulting
  destinations are a validation error.
- `applications` replaces the source's single application entirely — it is not additive.

### Interaction with dependencies

Per the composable-metadata use case: if a steering file declares `depends` and a dependency
resolves (post-override) to a narrower pattern than the dependent, the dependent inherits
the narrower scope. If a consumer override widens a dependent beyond its dependency's
scope, that is reported as a conflict — never silently clipped.

## State Directory

```
.combobulate/
├── state.json            # Machine-managed timing state + upstream cache (GITIGNORED)
├── resolutions.toml      # Human conflict resolutions + advisory acks (COMMITTED)
└── audit.log             # Permission propagation events, append-only (COMMITTED)
```

There is deliberately NO record of what was applied — no lockfile, no digest inventory.
Assets are frequently patched into consumer-owned files, so tracking what has and hasn't
been patched or overwritten is not reliably possible. Instead, `check` performs an ensure
assessment: expected state is recomputed from this config plus upstream declarations on
every run, compared live against the working tree, and managed content is discovered by
its in-file markers (see Architecture Overview draft).

### `state.json` (gitignored)

Per-developer timing state and a cache of fetched upstream content:

```json
{
  "upstreams": {
    "org-platform": {
      "last_fetch": "2026-08-09T17:30:00Z",
      "cooldown_expires": "2026-08-16T17:30:00Z",
      "cache": "sha-of-cached-clone"
    }
  }
}
```

**Why gitignored**: per-developer timing and cache, irrelevant to others, regenerable from
scratch. A fresh clone fetches and reaches identical assessment conclusions — no state file
carries any authority.

### `resolutions.toml` (committed)

Records explicit conflict resolutions:

```toml
[[resolutions]]
created = "2026-08-09"
description = "Prefer org-platform's line-length over security-team's"
key = "tool.ruff.line-length"
prefer_upstream = "org-platform"
reason = "Team consensus: 120 chars is our standard"

# Resolution expires if either upstream changes their value
expires_on_change = true

# Pins: "this value is deliberately ours." Never overwritten by sync regardless of
# grant; check reports BOB702 (visible, acknowledged, non-failing) instead of BOB304.
# A pin records a decision; an [ignore] entry hides a finding — different tools.
[[pins]]
key = "tool.ruff.line-length"
value = 100
reason = "Team standard predates org default"
```

**Why committed**: conflict resolutions, pins, and advisory acks are project-level policy.
All developers must see the same decisions. Provides an audit trail.

## Multi-Root Workspace Layout

For monorepos with independent configuration zones. The model deliberately mirrors uv
workspaces: the root declares **members** by glob, each member root carries its own config,
and shared definitions live in a root-level **catalog** that members reference by name.

```
monorepo/
├── .combobulate.toml              # Root config: members + catalog + policy
├── services/
│   ├── api/
│   │   ├── .combobulate.toml     # Member config: opt-ins, selection, grants
│   │   └── .combobulate/
│   └── worker/
│       ├── .combobulate.toml
│       └── .combobulate/
└── packages/
    └── shared/                    # Matches no member glob = not managed
```

### Root config in workspace mode

```toml
version = "1"

[workspace]
# Member discovery by glob, like [tool.uv.workspace] members/exclude.
# A matched directory is a member iff it contains .combobulate.toml.
members = ["services/*", "tools/cli"]
exclude = ["services/legacy-*"]

# ─── Workspace policy ────────────────────────────────────────
[workspace.policy]
# May members register upstreams that are not in the catalog?
# false = the catalog IS the org's supply chain surface.
allow_member_upstreams = true

# Catalog entries every member MUST opt into. `check --all` fails
# for any member missing them. This is the adoption-assurance knob.
required = ["security-team"]

# ─── Catalog: shared upstream definitions ────────────────────
# Entries are INERT until a member opts in by name. Declaring an
# upstream here trusts nothing by itself.

[workspace.catalog.upstreams.org-platform]
source = "git+https://github.com/org/platform-config.git"
ref = "v2.1.0"

# Ceiling grants: the MAXIMUM any member may grant this upstream.
# Members may narrow (grant less); they can never widen. Raising a
# ceiling means editing this one reviewed file.
[workspace.catalog.upstreams.org-platform.grants]
linting = "enforce"
security = "enforce"
agents = "supply"
formatting = "suggest"

[workspace.catalog.upstreams.security-team]
source = "git+https://github.com/org/security-baseline.git"
ref = "v3.0.0"

[workspace.catalog.upstreams.security-team.grants]
security = "enforce"
permissions = "enforce"

[workspace.catalog.upstreams.security-team.gates]
allow_blocking = true      # Workspace has decided this upstream may gate agent work
```

### Member config: opt-in by name

```toml
version = "1"

[project]
id = "github.com/org/monorepo/services/api"

[[upstreams]]
catalog = "org-platform"          # Opt into the catalog entry — one line
select = ["python", "security", "linting"]

# Grants default to the catalog ceiling. A member may narrow:
[upstreams.grants]
formatting = "read"               # Narrower than the ceiling's "suggest" — allowed
# security = "override"           # ERROR: exceeds ceiling ("enforce") — validation fails

[[upstreams]]
catalog = "security-team"         # Required by workspace policy
select = ["security", "all-languages"]
```

### Inheritance rules: explicit opt-in, ceilings, never widening

There is still **no implicit inheritance** — a member with no `catalog =` reference gets
nothing from the root. What changed from a bare registry:

1. **Opt-in is one line, adoption is auditable.** `catalog = "org-platform"` replaces
   re-declaring source/ref/grants in every member. "Why is this upstream syncing here?" is
   answered by exactly two files: the member config (names the opt-in) and the root catalog
   (defines it). Never a directory-tree walk.

2. **Catalog grants are ceilings.** Effective grant =
   `min(member_grant ≤ catalog_ceiling, upstream_request)`, deny still absolute. A
   compromised or careless member config cannot escalate past workspace policy; escalation
   requires a root-config PR — one reviewed file, bounded blast radius.

   **Ceiling raises take effect for defaulted members.** A member that omits explicit
   grants follows the ceiling — that is the adoption mechanism, and it makes the root catalog
   a reviewed, high-sensitivity file (CODEOWNERS it like CI config). A member that wants
   immunity from ceiling movement pins explicit grants; `combobulate config show` displays
   every effective grant with its provenance (member-pinned vs. ceiling-defaulted) so the
   trust picture is always inspectable.

3. **Adoption is enforceable without inheritance.** `policy.required` makes `check --all`
   (and CI) fail for members that haven't opted into mandated upstreams — the workspace
   ensures adoption while each member's trust remains locally legible. Pair with
   `allow_member_upstreams = false` to make the catalog the complete supply-chain surface.

4. **Version coordination lives in one place.** The catalog pins `ref`; bumping the
   platform config version is a single root edit, and each member's next sync applies the
   new declarations to that member's tree in its own reviewable diff.

### Cross-workspace commands

```bash
combobulate check --all                    # Iterate all members + root, independent runs
combobulate sync --root services/api       # Operate on one member
combobulate workspace list                 # Resolved members, opt-ins, policy compliance
combobulate workspace verify               # Members vs. policy: required opt-ins, ceilings
```

`--all` iterates member roots discovered from the globs. Each member is processed
independently with its own config, state, and resolution history — the catalog is
resolved read-only at load time and each member sees a frozen view of it.

## Security Analysis

### Threat Model

`.combobulate.toml` is committed to the repo. An attacker who can modify it could:

1. **Add a malicious upstream** — pointing to attacker-controlled repo.
2. **Escalate permissions** — change `suggest` → `override` on an existing upstream.
3. **Expand tag selection** — add tags that pull in unexpected assets.
4. **Disable safety** — set `auto_accept_permissions = true` or `on_conflict = "prefer-upstream"`.
5. **Remove deny rules** — allow an upstream to touch previously protected paths.

### Mitigations

**1. Code review.** `.combobulate.toml` changes are as sensitive as CI pipeline or Dockerfile
changes. A combobulate-provided hook can flag changes to this file for mandatory review.

**2. Deny is absolute.** A `[[upstreams.deny]]` rule cannot be overridden by the upstream,
regardless of its grant level. Deny is the consumer's veto.

**3. Grants are ceilings.** The effective permission is `min(consumer_grant, upstream_request)`.
Even if a consumer grants `override`, the upstream only exercises what it declares it needs
in its `upstream.toml`. A compromised upstream that starts requesting more than the consumer
granted gains nothing — the excess request is inert, and `check` reports "upstream requests
more than granted" so the escalation attempt is visible without any stored history.

**4. Ref pinning.** `ref = "v2.1.0"` pins the upstream to a specific commit/tag. New assets
or changed tag rules only arrive when the consumer explicitly bumps the ref. For
security-critical upstreams, pinning is recommended.

**5. First-time confirmation defaults to on.** `auto_accept_new_assets = false` and
`auto_accept_permissions = false` mean sync always stops to show what's new before applying.

**6. No implicit inheritance in workspaces; ceilings only narrow.** A member gets nothing
without a named opt-in, and member grants can never exceed catalog ceilings. The root
catalog is the single reviewed file where trust can widen — treat it with CI-config-level
review controls.

**7. Stateless assessment.** `check` recomputes expected state from config + upstream
declarations every run and compares it live against the tree. There is no applied-state
record to poison: a PR that tampers with managed content fails `check` in CI because the
recomputation disagrees, not because a ledger says so. See Security Model draft.

### Trust Establishment Chain

```
Human decision (bootstrap / manual edit / PR review)
  → .combobulate.toml (committed, reviewable, auditable)
    → Upstream registered with scoped grants + tag selection
      → Upstream operates within min(grant, request) effective permission
        → Assets synced to declared destinations (reviewable in PR)
        → External files modified ONLY with explicit permissions scope grant
          + first-time confirmation unless auto_accept = true
```

## Effective Permission Calculation

```
effective = min(consumer_grant_for_scope, upstream_requested_for_scope)
```

With deny override:

```
if any consumer deny rule matches the scope:
    effective = deny (absolute, regardless of grants)
else:
    effective = min(grant, request)
```

This means:

- Consumer grants `enforce` + upstream requests `enforce` → effective `enforce`
- Consumer grants `enforce` + upstream requests `suggest` → effective `suggest`
- Consumer grants `suggest` + upstream requests `enforce` → effective `suggest`
- Consumer deny on scope → effective `deny` regardless of everything else

## Operational Commands

```bash
# Bootstrap (creates .combobulate.toml)
combobulate bootstrap git+https://github.com/org/platform-config.git --select "python,security"
combobulate bootstrap https://config.example.com/setup.json --preset python-backend

# Upstream management
combobulate upstream add --name team-style \
    --source "git+https://github.com/org/team-style.git" \
    --select "formatting" --grant "formatting=suggest"
combobulate upstream remove team-style
combobulate upstream list

# Tag management
combobulate tags list                        # Show selected tags per upstream
combobulate tags add org-platform review     # Add a tag selection
combobulate tags remove org-platform review  # Remove a tag selection

# Configuration inspection
combobulate config show                      # Resolved effective config
combobulate config validate                  # Schema + semantic validation

# Multi-workspace
combobulate workspace list
combobulate check --all
combobulate sync --workspace services/api
```

## File Ownership Summary

| File                            | Owner    | Committed | Modified by                |
| ------------------------------- | -------- | --------- | -------------------------- |
| `.combobulate.toml`             | Consumer | Yes       | Human / bootstrap          |
| `.combobulate/state.json`       | Machine  | No        | combobulate (any command)  |
| `.combobulate/resolutions.toml` | Consumer | Yes       | Human / combobulate assist |
| `.combobulate/audit.log`        | Machine  | Yes       | combobulate sync (append)  |
| Synced asset files              | Upstream | Yes       | combobulate sync           |

## Systems-Level Considerations

### Atomicity

Config file writes use temp-file + atomic rename (POSIX `rename(2)`). Interrupted writes
leave the previous version intact.

### Concurrent Access

Not supported, not detected. Acceptable because:

- Bootstrap is one-time.
- Sync is developer-initiated, not background.
- Check/validate are read-only.

If a background sync daemon is added later, a process lock (advisory file lock at
`.combobulate/.lock`) will gate it.

### Schema Migration

- combobulate detects version mismatch on first invocation.
- Offers migration: `combobulate config migrate`
- Old version backed up to `.combobulate/config.v1.bak`
- Newer combobulate always reads older schemas (forward-compatible).
- Older combobulate rejects newer schemas with a version requirement message.

### Performance

- Config parsed once per invocation, cached in memory.
- State file bounded: ~200 bytes of timing/cache metadata per upstream. Not a concern.
- Multi-workspace: each workspace processed independently, no shared state.

## Relationship to Other Concepts

- Created by → Bootstrap (see: Bootstrap Manifest draft)
- Upstreams fetched by → combobulate-transport crate
- Grants evaluated by → combobulate-permissions crate
- Tag resolution executed by → combobulate-bootstrap crate (reused at sync time for
  new tag additions)
- Shared asset model defined by → Bootstrap/Configuration Relationship draft
- Conflict resolutions triggered by → Use Case: Conflict Detection
- Permission scope grants gate → Use Case: External Permission Propagation
- Harness declarations control → Use Case: Agent Definition Distribution
- Cooldown configs control → Use Case: Cooldown-Gated Sync
- Deny rules interact with → Use Case: External Permission Gates (block mode)
- Tag overrides interact with → Use Case: Config Assertion (destination control)
- Stateless assessment, threat model → Security Model draft
- BOB codes, finding output, suppression rules → Diagnostics draft
- Layered file-ownership picture → Architecture Overview draft
- Workspace catalog ceilings bound → grants everywhere they appear in this document
