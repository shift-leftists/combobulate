---
inclusion: manual
---
# Draft: Upstream Asset Layout — Neutral vs. Harness-Specific Directories

## The Question

Should upstream repositories organize assets by authoring mode (neutral vs. harness-native)
in their directory structure? Specifically:

```
.combobulate/assets/
├── steering/
│   ├── neutral/          # YAML definitions, transformed per harness
│   │   ├── python-style.yaml
│   │   └── security-policy.yaml
│   └── kiro/             # Pre-authored Kiro-native, distributed as-is
│       ├── spec-workflow.md
│       └── rust-formatting.md
├── hooks/
│   ├── neutral/
│   │   └── lint-on-save.yaml
│   └── kiro/
│       └── security-gate.json
├── agents/
│   ├── neutral/
│   │   └── code-reviewer.yaml
│   ├── kiro/
│   │   └── spec-writer.md
│   └── cursor/
│       └── pair-programmer.mdc
```

vs. a flat layout where format is declared in metadata rather than directory position:

```
.combobulate/assets/
├── steering/
│   ├── python-style.yaml        # metadata says: neutral
│   ├── spec-workflow.md          # metadata says: kiro-native
│   └── security-policy.yaml     # metadata says: neutral
├── hooks/
│   └── ...
├── agents/
│   └── ...
```

## Analysis: Directory-Based Format Discrimination

### Advantages

**1. Immediate visual clarity.** A contributor looking at the upstream repo instantly knows:
- `neutral/` = these get transformed, authored in YAML, serve all harnesses
- `kiro/` = these are pre-baked Kiro files, distributed verbatim
- `cursor/` = these are Cursor-specific

No need to open files or read metadata to understand what something is. The directory IS
the declaration.

**2. Tooling simplification.** The combobulate pipeline can dispatch on path:
- `neutral/*` → parse YAML, run transform per consumer's declared harnesses
- `kiro/*` → copy to `.kiro/...` if consumer declares `kiro = true`, skip otherwise
- `cursor/*` → copy to `.cursor/...` if consumer declares `cursor = true`, skip otherwise

No sidecar metadata needed for format detection. The directory encodes the content-kind.

**3. Editing UX.** Authors get proper IDE support:
- Files in `kiro/` are `.md` with YAML front-matter → IDE gives Kiro-aware completions
- Files in `cursor/` are `.mdc` → IDE recognizes Cursor format
- Files in `neutral/` are `.yaml` → IDE gives YAML schema validation

No ambiguity about "is this YAML a neutral definition or a raw file?"

**4. Git diffing.** Changes to `neutral/python-style.yaml` are clearly "this will affect
all harnesses." Changes to `kiro/spec-workflow.md` are clearly "this only affects Kiro
consumers." Reviewers instantly know the blast radius from the file path.

**5. Selective cloning.** For large upstreams, consumers could theoretically sparse-checkout
only the directories they need (neutral + their harness). Not critical but free.

### Disadvantages

**1. Directory proliferation.** An upstream supporting 4 harnesses has:
`neutral/`, `kiro/`, `cursor/`, `copilot/`, `windsurf/` — plus one per future harness.
That's manageable for agents (where native authoring is common) but potentially noisy for
hooks (where most are neutral and only a few are harness-specific).

**2. Hybrid assets need a decision.** An agent authored in neutral format but with a Kiro
override (hybrid mode from the agent-distribution use case) — where does it live? The neutral
YAML goes in `neutral/`, the Kiro override goes in `kiro/overrides/`? That's workable but
adds a sub-convention.

**3. Moving an asset between modes requires a file move.** If a neutral steering file becomes
harness-specific (the team decides the transform isn't good enough, they want to hand-author
the Kiro version), it moves from `neutral/` to `kiro/`. Git sees a delete + add rather than
a rename. Minor inconvenience.

## Recommended Layout

The directory-based approach wins on clarity, tooling, and review ergonomics. The
disadvantages are minor and have straightforward mitigations.

### Full Convention

```
.combobulate/
├── upstream.toml                    # Self-description
├── advisories.toml                  # Urgency signals (see: Cooldown-Gated Sync)
└── assets/
    ├── steering/
    │   ├── neutral/                 # Transformed per harness
    │   │   ├── python-style.yaml
    │   │   ├── security-policy.yaml
    │   │   └── commit-conventions.yaml
    │   ├── kiro/                    # Kiro-native, verbatim distribution
    │   │   ├── spec-workflow.md
    │   │   └── project-context.md
    │   ├── copilot/                 # Copilot-native
    │   │   └── repo-instructions.md
    │   └── shared/                  # Raw files distributed to ALL harnesses
    │       └── ...                  #   (rare — for truly format-identical content)
    ├── hooks/
    │   ├── neutral/
    │   │   ├── lint-on-save.yaml
    │   │   └── test-on-commit.yaml
    │   └── kiro/
    │       └── security-gate.json
    ├── agents/
    │   ├── neutral/
    │   │   ├── code-reviewer.yaml
    │   │   └── security-auditor.yaml
    │   ├── kiro/
    │   │   └── spec-writer.md
    │   └── cursor/
    │       └── pair-programmer.mdc
    └── assertions/                  # Config assertions (always "neutral" — no harness concept)
        ├── ruff-config.toml
        └── gitignore-secrets.toml
```

### Rules

1. **`neutral/`** — files here are YAML (or TOML for assertions). They carry a superset
   schema and get transformed into each harness's native format during sync. One source →
   N outputs.

2. **`<harness>/`** (kiro, cursor, copilot, windsurf, etc.) — files here are in the
   harness's native format. They are distributed verbatim (with only management headers
   injected) to consumers who have declared that harness. One source → one output.

3. **`shared/`** — rare escape hatch for content that is literally the same file for all
   harnesses (e.g., a plain markdown doc that doesn't need transformation). Distributed to
   all consumers regardless of harness declaration.

4. **`assertions/`** — config assertions have no harness concept (they target project config
   files like `pyproject.toml`, not harness-specific locations). Always TOML. No subdirectory
   needed.

5. **No sidecar metadata for format detection.** The directory position tells combobulate
   everything it needs to know about how to process the file. Sidecar `.meta.toml` files
   still exist for tags, destination overrides, and requirements — but NOT for format/mode.

### Hybrid Mode (neutral + override)

For the hybrid authoring mode (neutral definition with per-harness override):

```
assets/agents/
├── neutral/
│   └── code-reviewer.yaml          # Base definition
└── kiro/
    └── overrides/
        └── code-reviewer.md         # Overrides the neutral transform for Kiro only
```

When combobulate processes `neutral/code-reviewer.yaml` for a Kiro consumer:
1. Check if `kiro/overrides/code-reviewer.md` exists (name match, different extension).
2. If yes: use the override file instead of the neutral transform.
3. If no: run the standard neutral → Kiro transform.

The override directory is a simple naming convention: `<harness>/overrides/<same-name>.<native-ext>`.

## How This Interacts with Tags

Tags are declared in sidecar metadata (`.meta.toml`) or in the `upstream.toml` asset
registry. The directory position does NOT replace tags — it complements them:

- **Directory** answers: "how should this file be processed?" (neutral, kiro-native, etc.)
- **Tags** answer: "who should receive this file?" (python projects, security-concerned, etc.)

```toml
# assets/steering/neutral/python-style.yaml.meta.toml
tags = ["python", "linting", "style"]
destination_template = "steering/python-style"   # Harness adapter adds prefix + extension
```

```toml
# assets/steering/kiro/spec-workflow.md.meta.toml
tags = ["workflow", "kiro-specific"]
destination = ".kiro/steering/spec-workflow.md"   # Exact path (native mode = exact control)
```

For neutral assets, the `destination_template` is a stem — the harness adapter decides the
full path:
- Kiro: `.kiro/steering/python-style.md`
- Cursor: `.cursor/rules/python-style.mdc`  (or wherever Cursor expects steering-like content)
- Copilot: `.github/instructions/python-style.instructions.md`

For native assets, the `destination` is the exact output path — no adapter transformation.

## Pipeline Dispatch

The combobulate sync pipeline dispatches based on directory position:

```rust
match asset_path_segment {
    "neutral" => {
        // Parse the neutral YAML schema
        // For each consumer-declared harness, run the harness transform
        // Output one file per harness
    }
    harness_name if known_harness(harness_name) => {
        // Consumer declared this harness?
        //   Yes → copy verbatim + inject management header
        //   No  → skip (not relevant to this consumer)
    }
    "shared" => {
        // Copy to all consumers regardless of harness
    }
    "assertions" => {
        // Record assertion (no harness concept)
    }
    "overrides" => {
        // Special: handled during neutral processing (see hybrid mode)
    }
}
```

No complex metadata parsing for dispatch. Path-based routing is O(1) and unambiguous.

## What This Means for Upstream Authors

**Adding a new steering file for all harnesses**: author a YAML in `steering/neutral/`,
add a `.meta.toml` with tags. Done. Combobulate transforms it for each harness.

**Adding a Kiro-specific agent**: drop a `.md` in `agents/kiro/`, add a `.meta.toml` with
tags. Done. Only Kiro consumers receive it. No neutral definition needed.

**Adding a file that's identical for everyone**: drop it in `steering/shared/`. Rare, but
available.

**Upgrading a neutral file to harness-native**: if the neutral transform isn't producing
good enough output for Kiro, add an override at `kiro/overrides/<name>.md`. The neutral
source stays (serving other harnesses); Kiro consumers get the hand-crafted version.

## Tradeoffs Accepted

| What we gain                              | What we accept                              |
|-------------------------------------------|---------------------------------------------|
| Instant visual clarity of authoring mode  | Directory proliferation for many harnesses  |
| Path-based dispatch (no metadata parsing) | File moves when changing authoring mode     |
| Proper IDE support per directory          | Override convention adds a sub-pattern      |
| Clear blast radius in code review         | `shared/` is a rare escape hatch           |
| Selective checkout possible               | Assertions don't fit the pattern (no harness concept) |

## Variants

An asset may ship in multiple **variants** — alternative renderings of the same logical
asset at different context costs, or focused for a specific harness. Variants exist so
consumers can manage context budgets deliberately: a harness loads applied steering and
agent content into model context, and a consumer with a tight budget accepts reduced
capability (a `light` steering file, a condensed agent) as an explicit trade.

Variants are declared in sidecar metadata, not by directory position — they change which
content is selected, never how it is processed:

```toml
# python-style.yaml.meta.toml
tags = ["python", "linting", "style"]
destination_template = "steering/python-style"
application = "overwrite"

[variants]
default = "normal"

[variants.normal]
source = "python-style.yaml"              # The asset file itself

[variants.full]
source = "python-style.full.yaml"
description = "Adds worked examples and rationale"

[variants.light]
source = "python-style.light.yaml"
description = "Anchor + delta only; examples omitted"

[variants.kiro-lean]
source = "python-style.kiro-lean.yaml"
harnesses = ["kiro-*"]
description = "Kiro-focused condensation; assumes the Kiro spec contracts are loaded"
```

Rules:

1. **The ladder variants are `light < normal < full`** — same intent, decreasing
   capability with decreasing context cost. Variants are hand-authored, never generated:
   transforms stay pure and mechanical, so a condensed variant is an authoring act
   (typically anchor + delta per the semantic-anchors approach), not a summarization.
2. **An asset with no `[variants]` table has a single implicit `normal` variant.**
   Variance is opt-in per asset; most assets never need it.
3. **Named non-ladder variants** (e.g. `kiro-lean`) are harness-focused renderings. They
   may restrict eligibility with `harnesses = [...]` globs and are only ever selected
   explicitly by the consumer — fallback never lands on them.
4. **Fallback walks the ladder toward `normal`.** A consumer requesting `light` from an
   asset that ships only `normal` gets `normal` under the default
   `variant_fallback = "nearest"`, or the asset is skipped with a BOB240 advisory under
   `"strict"`.
5. **One variant per asset per root.** The selected variant is resolved during Selection;
   the Ensure Assessment's expected state is the selected variant's content, and the
   Managed Marker records which variant was applied. Switching variants is ordinary
   unapplied drift — sync applies the newly selected variant.

## Security Considerations for Upstream Authors

The layout has security-relevant consequences (full model in the Security Model draft):

- **Hooks and MCP-related assets are executable-class.** Anything under `hooks/`, and any
  agent definition embedding MCP servers or permission rules, gets stricter distribution
  rules (minimum `supply` grant, never auto-accepted, static command lints at plan time).
  Authors should expect consumers to see the fully resolved command line at confirmation —
  write hook commands accordingly (no `curl | sh`, no paths outside the workspace).
- **Removing or retagging an asset divests it downstream.** Consumers' `check` reports
  content the current declarations no longer produce as divestment candidates. For planned
  removals, declare deprecation in the asset's sidecar metadata (`deprecated = true`,
  `removal_after = "2026-10-01"`) so consumers get the early warning *before* the asset
  disappears, rather than discovering an orphan after the fact.
- **No symlinks anywhere under `.combobulate/`.** Symlinked assets are validation errors on
  the consumer side; don't author them.
- **Directory position is load-bearing.** Because dispatch is path-based, moving a file
  between `neutral/` and `<harness>/` changes how it is processed — review moves under
  `.combobulate/assets/` with the same care as content changes.

## Relationship to Other Drafts

- Neutral format schema defined in → Use Case: Agent Definition Distribution (for agents),
  Use Case: Hook Definition Transformation (for hooks)
- Sidecar metadata uses tags from → Bootstrap/Configuration Relationship draft
- Destination templates resolved by harness adapters from → Agent Definition Distribution
- Assertions processed independently from → Use Case: Config Assertion
- Override naming convention parallels → hybrid authoring mode in Agent Definition Distribution
