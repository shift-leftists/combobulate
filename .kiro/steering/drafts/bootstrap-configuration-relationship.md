---
inclusion: manual
---
# Draft: Bootstrap and Configuration — Shared Asset Model

## The Duplication Problem

As currently drafted, there's unnecessary repetition between three layers:

1. **Bootstrap manifest** — declares features, their assets, their upstreams, and grants.
2. **Consumer configuration** (`.combobulate.toml`) — re-declares the same upstreams, grants,
   and feature set that bootstrap already resolved.
3. **Upstream repositories** — contain the actual assets but also carry metadata about what
   they provide, what they require, and what permissions they need.

This creates a three-way maintenance burden: change an upstream's grant scope and you need to
update the manifest, every consumer's config, and potentially the upstream's own metadata.
For an organization with 50 repos consuming from 5 upstreams, that's untenable.

## The Insight: Assets Are the Configuration

The fundamental realization is that an upstream repository IS the bootstrap manifest IS the
configuration source. These shouldn't be three separate concepts that duplicate each other.
They should be one concept viewed from different angles:

- **The upstream repo** holds assets AND declares what it provides (features, requirements,
  conflicts) AND declares what permissions it needs to function.
- **The consumer config** records only: which upstreams do I trust, what did I opt into, and
  where are my local overrides.
- **Bootstrap** is just the first sync — it discovers what's available, the user selects, and
  the consumer config is generated.

## Proposed Model: Tagged Flat Configurations

Instead of hierarchical manifests with complex feature trees, the upstream repository
declares its assets as a flat set of tagged configurations. Tags are simple labels that
describe what an asset is for, and the consumer selects by tag expression.

### Upstream Repository Layout

```
platform-config/                    # An upstream repository
├── .combobulate/
│   ├── upstream.toml               # Self-description: what this upstream provides
│   └── assets/
│       ├── steering/
│       │   ├── python-style.md           # tags: [python, linting, style]
│       │   ├── rust-style.md             # tags: [rust, linting, style]
│       │   ├── security-scanning.md      # tags: [security, all-languages]
│       │   └── commit-conventions.md     # tags: [git, workflow, all-languages]
│       ├── agents/
│       │   ├── code-reviewer.yaml        # tags: [review, all-languages]
│       │   ├── python-specialist.yaml    # tags: [python, review]
│       │   └── security-auditor.yaml     # tags: [security, review]
│       ├── hooks/
│       │   ├── lint-on-save.yaml         # tags: [linting, all-languages]
│       │   └── security-check.yaml       # tags: [security, pre-commit]
│       └── assertions/
│           ├── ruff-config.toml          # tags: [python, linting]
│           └── gitignore-secrets.toml    # tags: [security, all-languages]
└── README.md
```

### Upstream Self-Description (`upstream.toml`)

```toml
[upstream]
name = "org-platform"
description = "Organization platform configuration standards"
version = "2.1.0"

# What permission scopes this upstream will operate in.
# The consumer must grant at least these for the upstream to function.
# This is a REQUEST, not a grant — the consumer decides.
[upstream.requested_permissions]
linting = "enforce"      # We want to enforce linting standards
formatting = "suggest"   # We recommend formatting but don't require
security = "enforce"     # Security policies are mandatory
agents = "supply"        # We provide agents, don't override existing
permissions = "suggest"  # We advise on IDE permissions, don't force

# Tags that this upstream provides assets for
[upstream.provides]
tags = ["python", "rust", "security", "linting", "formatting",
        "git", "workflow", "review", "pre-commit", "all-languages"]

# Conflicts with other known upstreams (optional)
[upstream.conflicts]
incompatible_with = ["legacy-platform-v1"]

# Asset-level tag constraints
[[upstream.tag_rules]]
# If you select "python", you must also select "linting"
if_selected = "python"
requires = ["linting"]

[[upstream.tag_rules]]
# "rust" and "python" can coexist (no exclusive groups for languages)
# but "strict-formatting" and "relaxed-formatting" cannot
if_selected = "strict-formatting"
conflicts_with = ["relaxed-formatting"]
```

### Asset Metadata (per-file sidecar or inline)

Each asset carries its own metadata declaring its tags, destination, and requirements:

```toml
# .combobulate/assets/steering/python-style.md.meta.toml
# (sidecar file — lives next to the asset)

tags = ["python", "linting", "style"]
destination = ".kiro/steering/python-style.md"
application = "overwrite"

# This asset requires the consumer to have these tags selected
requires_tags = ["python"]

# This asset is incompatible with
conflicts_with_tags = ["legacy-python-style"]
```

Alternatively, for agents and hooks that already use YAML with metadata, the tags can be
inline (a `combobulate:` metadata block within the file). For steering files (markdown), a
sidecar `.meta.toml` avoids polluting the content.

### Consumer Configuration (simplified)

Because the upstream self-describes, the consumer config becomes much simpler:

```toml
version = "1"

[project]
id = "github.com/org/my-service"

[harnesses]
kiro = true
copilot = true

# ─── Upstreams: just trust + tag selection ───────────────────

[[upstreams]]
name = "org-platform"
source = "git+https://github.com/org/platform-config.git"

# What tags do I want from this upstream?
# This replaces "features" — it's just tag selection.
select = ["python", "security", "linting", "review", "all-languages"]

# What permissions do I grant? (must meet or exceed upstream's request)
[upstreams.grants]
linting = "enforce"
formatting = "suggest"
security = "enforce"
agents = "supply"
# Note: did NOT grant "permissions" — so this upstream can only advise,
# not propagate external permission files.

# Optional: per-tag overrides
[upstreams.overrides.python]
# For python-tagged assets specifically, override the destination
steering_prefix = ".kiro/steering/backend/"


[[upstreams]]
name = "security-team"
source = "git+https://github.com/org/security-baseline.git"
select = ["security", "all-languages"]

[upstreams.grants]
security = "enforce"
permissions = "enforce"  # This upstream CAN enforce permission policies

# ─── Sync behavior ──────────────────────────────────────────

[sync]
on_conflict = "stop"
auto_accept_permissions = false
```

**What disappeared**:
- No `[features]` section. Tags replace features. Selecting tags is selecting features.
- No duplication of what the upstream provides — that lives in the upstream's `upstream.toml`.
- No re-declaration of asset destinations — those are declared by the upstream's asset
  metadata (overridable per-tag by the consumer if needed).
- No re-declaration of requirements/conflicts — those are in the upstream's tag rules.

## How Bootstrap Works in This Model

Bootstrap is just "look at an upstream for the first time and select tags":

```bash
combobulate bootstrap git+https://github.com/org/platform-config.git
```

1. Clone the upstream (shallow, temp).
2. Read `.combobulate/upstream.toml` — discover what tags are available.
3. Present the available tags to the user (interactive or via `--select` flags).
4. Resolve tag rules (requirements, conflicts) against the user's selection.
5. Generate `.combobulate.toml` with the upstream registered and tags selected.
6. Run the first sync — pull selected assets into the consumer's repo.
7. Clean up temp clone.

**Bootstrap IS the first sync.** There's no separate "bootstrap creates config, then sync
reads config" — it's one continuous operation. The config is generated mid-flight and then
immediately acted upon.

For HTTP-based manifests (legacy or external systems that don't use the git-based model),
a compatibility layer translates the JSON manifest into the equivalent of an `upstream.toml`
+ tagged assets. The consumer doesn't know or care whether the upstream is a git repo or an
HTTP manifest — the resolved result is the same.

## Tag System Properties

### Tags are flat, not hierarchical

```
Tags: [python, linting, style, backend, security, all-languages]
NOT: python.linting.style.backend
```

Flat tags compose freely. Hierarchy implies subsumption (selecting `python` would imply
selecting `python.linting`), which creates implicit behavior. Flat tags require explicit
selection, which is safer and more predictable.

### Tag expressions for selection

The `select` field supports simple expressions:

```toml
# Select all assets tagged with python OR security
select = ["python", "security"]

# Select assets tagged with BOTH python AND linting
select = ["python+linting"]

# Select everything except rust-specific assets
select = ["all-languages", "!rust"]
```

This keeps selection expressive without needing a query language.

### Tags vs. features: why this is better

| Concern                | Feature model (current draft) | Tag model (proposed)           |
|------------------------|-------------------------------|--------------------------------|
| Where metadata lives   | In the manifest (centralized) | In the upstream repo (distributed) |
| Adding a new asset     | Edit the manifest feature def | Add file + sidecar metadata    |
| Requirements/conflicts | Per-feature in manifest       | Per-tag rules in upstream.toml |
| Consumer selection     | Enable feature by name        | Select tags                    |
| What gets synced       | All assets in enabled features| Assets matching selected tags  |
| Granularity            | Feature-level (coarse)        | Asset-level (fine)             |
| Combinability          | Limited (exclusive groups)    | Free composition via tags      |

The tag model eliminates the "feature definition maintenance" problem. The upstream author
doesn't maintain a feature tree — they just tag each asset with what it's relevant to, and
the consumer selects tags.

## Shared Assets Across an Organization

For an org with 50 repos consuming from the same upstream:

**With the feature model**: each repo's `.combobulate.toml` would list the same features,
same grants, same upstream URL. Change a grant scope at the org level → edit 50 files.

**With the tag model**: each repo's `.combobulate.toml` just says `select = [...]` and the
upstream's `upstream.toml` carries the permission request, tag rules, and asset metadata.
Change what "security" means → update the upstream repo. All 50 consumers get the change on
next sync (within their granted permission level). No consumer config changes needed.

The grant in the consumer config is the MAXIMUM the upstream can do. The upstream's
`requested_permissions` is what it WANTS to do. The effective permission is
`min(consumer_grant, upstream_request)`. This means:

- Upstream requests `enforce` on security → consumer grants `enforce` → effective: `enforce`
- Upstream requests `enforce` on security → consumer grants `suggest` → effective: `suggest`
- Upstream requests `override` on agents → consumer grants `supply` → effective: `supply`

The consumer always has the final word. But most consumers in an org will grant what's
requested, because the org told them to (via bootstrap or policy).

## Bootstrap Manifest as Compatibility Layer

For organizations that want a "one-click setup" experience, the bootstrap manifest still
exists as a thin layer:

```json
{
  "version": "1",
  "description": "Backend service quick-start",
  "upstream": "git+https://github.com/org/platform-config.git",
  "default_tags": ["python", "security", "linting", "review", "all-languages"],
  "default_grants": {
    "linting": "enforce",
    "security": "enforce",
    "agents": "supply",
    "formatting": "suggest"
  }
}
```

This is NOT a full manifest with feature definitions — it's a shortcut that says "register
this upstream with these tags and these grants." The actual asset definitions, requirements,
and conflicts live in the upstream repo. The manifest is just a pointer with sensible
defaults.

A single manifest can offer multiple presets:

```json
{
  "version": "1",
  "upstream": "git+https://github.com/org/platform-config.git",
  "presets": {
    "python-backend": {
      "tags": ["python", "security", "linting", "review", "all-languages"],
      "grants": { "linting": "enforce", "security": "enforce", "agents": "supply" }
    },
    "rust-service": {
      "tags": ["rust", "security", "linting", "review", "all-languages"],
      "grants": { "linting": "enforce", "security": "enforce", "agents": "supply" }
    },
    "minimal": {
      "tags": ["security", "all-languages"],
      "grants": { "security": "enforce" }
    }
  }
}
```

```bash
combobulate bootstrap https://config.example.com/quick-start.json --preset python-backend
```

## What This Means for the Existing Drafts

- **`bootstrap-manifest.md`** needs revision: the full feature-tree manifest becomes a thin
  preset layer over the tag model. The resolution algorithm simplifies (tags + tag_rules
  replace feature deps/conflicts).
- **`consumer-configuration.md`** simplifies: `[features]` section goes away, replaced by
  `select = [...]` per upstream. Grants stay. Harnesses stay. Multi-workspace stays unchanged.
- **Upstream repos become the source of truth** for what they provide. This distributes
  maintenance and eliminates the central manifest as a bottleneck.
- **Adding a new asset to an org's standards** becomes: add the file to the upstream repo
  with appropriate tags. Every consumer selecting those tags gets it on next sync. No manifest
  edits, no consumer config edits.

## Security Implications of the Tag Model

**Positive**:
- Reduced attack surface on the manifest (it's just a pointer, not a definition)
- Asset metadata is co-located with assets (easier to audit: "what does this file do?")
- Grants are per-upstream, not per-feature (simpler permission model)
- No transitive feature resolution that could hide what's being adopted

**Requires care**:
- An upstream could add new assets tagged with existing tags, and consumers would
  automatically receive them on next sync. This is a feature (org can push new standards)
  and a risk (compromised upstream can inject content).
- Mitigation: `sync` always shows a diff before applying. First-time assets require
  confirmation unless `auto_accept_new_assets = true` (defaults to false).
- Mitigation: consumers can pin to a specific upstream commit/tag:
  `source = "git+https://...@v2.1.0"` — new assets only arrive on explicit version bump.

**Unchanged**:
- Consumer still grants permissions explicitly
- Deny rules still absolute
- External permission propagation still requires specific scope grant
- Multi-workspace still has no inheritance
