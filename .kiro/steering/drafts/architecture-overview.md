---
inclusion: manual
---
# Draft: Configuration Architecture Overview

## Purpose

A single-page mental model of where configuration lives, who edits it, and how granular
distribution works — so that adopting combobulate reduces configuration burden instead of
adding a new layer of it. The test for every design choice here: **day-2 operations should
touch as few files as possible, and "why is this here?" should be answerable from at most
two files.**

## The Layers

```
┌─────────────────────────────────────────────────────────────────┐
│ UPSTREAM REPO (source of truth for WHAT exists)                 │
│   .combobulate/upstream.toml     what I provide, what I request │
│   .combobulate/advisories.toml   urgency signals                │
│   .combobulate/assets/**         tagged assets + sidecar meta   │
└──────────────────────────┬──────────────────────────────────────┘
                           │  transport (TLS, hardened clone)
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│ CONSUMER TRUST LAYER (source of truth for WHO is trusted)       │
│   .combobulate.toml (root)       workspace members + catalog    │
│   .combobulate.toml (member)     opt-ins, selection, grants     │
└──────────────────────────┬──────────────────────────────────────┘
                           │  resolution → selection → filtering
                           │  → planning (pure transforms)
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│ DECISION RECORD LAYER (source of truth for HUMAN decisions)     │
│   .combobulate/resolutions.toml  conflict decisions, advisory   │
│                                  acknowledgments                │
│   .combobulate/audit.log         permission propagation events  │
└──────────────────────────┬──────────────────────────────────────┘
                           │  apply (from frozen plan, atomic)
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│ OUTPUT LAYER (harness-native, marker-owned)                     │
│   .kiro/** .cursor/** .github/** AGENTS.md sections …           │
│   external permission files (only with `permissions` grant)     │
│                                                                 │
│ EPHEMERA (gitignored): .combobulate/state.json — timing, cache  │
└─────────────────────────────────────────────────────────────────┘
```

## Files of Record

| File | Owner | Committed | Edited by | Edit frequency |
| --- | --- | --- | --- | --- |
| `upstream.toml`, assets | Upstream team | yes (upstream repo) | upstream authors | often — this is where org standards evolve |
| Root `.combobulate.toml` | Platform/workspace owners | yes | humans, reviewed | rare — new upstream, ceiling change |
| Member `.combobulate.toml` | Each team | yes | humans, reviewed | rare — opt-in, tag change |
| `resolutions.toml` | Each team | yes | humans (assisted) | only on conflicts/acks |
| `audit.log` | Machine | yes | `sync` (append-only) | on permission propagation |
| `state.json` | Machine | no | every command | constantly, irrelevant to others |
| Synced outputs | Upstream (via markers) | yes | `sync` only | on upstream change |

## Declare Once

Every fact has exactly one home. Anything appearing in two files is a design bug:

- **What an asset is, where it goes, who it's for** → upstream (asset + sidecar meta).
- **What an upstream may do at most** → workspace catalog (ceiling) in the root config.
- **What a root actually wants and grants** → member config (selection + grants ≤ ceiling).
- **What content combobulate placed** → the content itself (in-file managed markers) —
  never a stored inventory. There is no record of "what was applied"; expected state is
  recomputed from config + upstream declarations on every run.
- **How a disagreement was settled** → resolutions.
- **Timing and caches** → state (gitignored, regenerable).

This is why day-2 operations are cheap:

| Org-level change | Files touched |
| --- | --- |
| Update a steering rule for everyone | 1 (upstream asset) — consumers pick it up on sync |
| Add a new asset to an existing tag | 1 (upstream) — no consumer edits anywhere |
| Raise what "security" enforces | 1 (upstream `upstream.toml`) — escalations hard-stop consumers for re-approval |
| Register a new upstream for a workspace | 1 (root catalog) + 1 line per member that opts in |
| Team adopts an additional concern | 1 line (member `select`) |
| Emergency policy push | 1 (upstream advisory) — gates surface it per trust level |

## Granular Distribution: Four Orthogonal Axes

Distribution granularity comes from four independent mechanisms, not one big matrix:

1. **Tags** decide *which assets* — flat labels, `(base | include) − exclude`, exclusion
   always wins. Selection expressions (`"python+linting"`, `"!rust"`) keep it expressive
   without a query language.
2. **Roots** decide *where* — each workspace member selects independently; a monorepo's API
   service and CLI tool can draw different tag sets from the same catalog entry.
3. **Grants** decide *how forcefully* — read < suggest < supply < enforce < override, per
   scope, bounded by `min(consumer_grant, upstream_request)` and workspace ceilings, with
   deny absolute. The same asset can be advisory for one root and enforced for another.
4. **Harness declarations + format generations** decide *in what shape* — neutral sources
   fan out to declared harnesses; version targeting skips or hard-stops incompatible
   consumers instead of emitting unparseable files.

Because the axes are orthogonal, an upstream author never writes "python steering, for the
api service, enforced, as Kiro gen-3" anywhere — each axis is declared where it belongs and
the pipeline composes them.

## Pipeline with Ensure and Gating

```
Resolution → Selection → Filtering → Planning → [Gate] → Action
     │            │           │          │                  │
  upstream     tags per    reduced    pure transforms    sync: atomic apply
  discovery,   root ∩      asset      into an           check: ensure assessment
  advisory     grants      set        immutable plan    validate: consistency only
  fetch                                                 divest: reverse-aware removal
```

**Check is an ensure assessment, not a ledger comparison.** Nothing records what was
applied — assets are frequently patched into consumer-owned files, so applied-state
tracking is not reliably possible and nothing depends on it. Every run recomputes the
expected state from consumer config + upstream declarations and classifies the tree:

| Classification | Meaning | Consequence |
| --- | --- | --- |
| satisfied | expected content present / assertion holds | nothing to do |
| unapplied | expected but missing or divergent | `sync` will apply |
| orphaned | managed content (marker-identified) the current resolution no longer produces — tag deselected, upstream removed, asset gone upstream | **early warning: "will be divested"**; `divest` removes it |
| deprecated | still expected, but the upstream has scheduled its removal (deprecation metadata) | warned ahead of time, before it ever becomes orphaned |

Divestment candidates surface in `check` *before* any removal happens — teams see what is
leaving and why, with the reverse dependency/conflict implications, ahead of running
`divest`. Managed content is discovered by in-file markers and managed-section markers, so
a fresh clone reaches identical conclusions to a long-lived checkout.

**The gate is a scoped ensure**, not a pipeline run. `combobulate gate` answers "may agent
work proceed?" by evaluating only advisory-affected assets against the tree, using the
per-developer upstream cache — no network by default (see Cooldown-Gated Sync).

## Single Root vs. Workspace

A single-root project is the degenerate workspace: one `.combobulate.toml` holding both
trust and selection, no catalog. Moving to a workspace later is mechanical — hoist upstream
sources into a root catalog, replace each member's `source` with `catalog = "name"`,
grants become ceiling-bounded. Nothing about assets, tags, or assessment semantics changes.

## Relationship to Other Drafts

- Trust/threat details → Security Model draft
- Catalog, ceilings, and workspace schema → Consumer Configuration draft
- Bootstrap as first sync (creates trust layer + first lock) → Bootstrap Manifest draft
- Advisory levels and gate wiring → Use Case: Cooldown-Gated Sync
- Asset layout and dispatch → Upstream Asset Layout draft
- Grant ladder semantics → Use Case: Agent Definition Distribution (permission table)
