---
inclusion: manual
---

# Use Case (Draft): Agent Definition Distribution and Harness Adaptation

## Problem

A team wants to distribute custom agent definitions (system prompts, tool access policies,
context rules) across multiple projects that use different IDE/agent harnesses. The agent
definition is authored once in a harness-neutral format; during sync, combobulate transforms
it into the harness-specific format for the consuming project.

The fundamental challenge is that every harness has converged on "a markdown file with some
metadata" — but they all disagree on where the file lives, what the metadata schema is, how
tool access is declared, and how multiple agents are organized.

## Harness Version Targeting

Agent definitions, hooks, and steering files must be able to target specific semantic versions
of a harness. Harnesses evolve their agent definition formats between major versions (e.g.,
Kiro CLI v2 agents used a different schema than Kiro CLI v3 agents). Distributing a v2
agent to a v3 project would produce a file the harness can't parse — or worse, silently
misinterprets.

### The Problem

- **Kiro has two variants**: Kiro IDE and Kiro CLI. They share `.kiro/agents/` but have
  different format support. Kiro CLI v2 supports agent types (e.g., JSON agent definitions)
  that were removed in Kiro CLI v3. Kiro IDE shipped at v3-equivalent and never supported
  the v2 agent types.
- A project may run Kiro IDE for interactive development AND Kiro CLI v2 for automation —
  both reading from the same `.kiro/` directory. Assets must be compatible with both, or
  the conflict must be surfaced.
- Cursor evolves its `.mdc` schema across versions.
- Copilot's `.instructions.md` format adds new front-matter fields over time.
- An upstream may support multiple harness versions simultaneously (some consumers on v2,
  others on v3).

Without version targeting, an upstream that updates its agents for Kiro CLI v3 would break
consumers still running Kiro CLI v2 automation.

### Harness Variants

A harness is identified by **product AND variant**. Products that ship multiple interfaces
(IDE, CLI, web) that read the same configuration directory but support different format
generations are modeled as separate harness variants:

| Harness variant | Product        | Config directory | Notes                                      |
| --------------- | -------------- | ---------------- | ------------------------------------------ |
| `kiro-ide`      | Kiro IDE       | `.kiro/`         | Always generation 3+                       |
| `kiro-cli`      | Kiro CLI       | `.kiro/`         | v2 = gen 2 (agent types, JSON); v3 = gen 3 |
| `cursor`        | Cursor         | `.cursor/`       | Single variant                             |
| `copilot`       | GitHub Copilot | `.github/`       | Single variant                             |
| `windsurf`      | Windsurf       | root             | Single variant                             |
| `claude-code`   | Claude Code    | `.claude/`       | Single variant                             |

### Consumer Declaration

The consumer's `.combobulate.toml` declares harness variants and their versions as semver:

```toml
[harnesses.kiro-ide]
enabled = true
version = "1.0.0"

[harnesses.kiro-cli]
enabled = true
version = "3.0.0"        # Kiro CLI v3 — shares gen 3 format with IDE
# version = "2.8.0"      # Use this if running Kiro CLI v2 automation

[harnesses.cursor]
enabled = true
version = "0.45.0"

[harnesses.copilot]
enabled = true
version = "2025.1.0"
```

A project can declare BOTH `kiro-ide` and `kiro-cli` simultaneously — developers use the
IDE while CI/automation uses the CLI. When both resolve to the same format generation,
combobulate writes one file. When they resolve to different generations, combobulate
surfaces the conflict.

The `version` field is the product's semver release version (`kiro --version`, IDE about
dialog). Combobulate maps this to an internal **format generation** using a generation map
shipped with the binary:

```toml
# Internal to combobulate (shipped with the binary, not user-facing config)

[harness_formats.kiro-ide]
[[harness_formats.kiro-ide.generations]]
generation = 3
version_range = ">=1.0.0"
capabilities = ["categories", "inline_permissions", "mcp_servers", "front_matter_v2"]

[harness_formats.kiro-cli]
[[harness_formats.kiro-cli.generations]]
generation = 2
version_range = ">=2.0.0, <3.0.0"
capabilities = ["agent_types", "json_agents", "basic_tools", "front_matter_v1"]
# Note: "agent_types" and "json_agents" are v2-only capabilities — removed in v3

[[harness_formats.kiro-cli.generations]]
generation = 3
version_range = ">=3.0.0"
capabilities = ["categories", "inline_permissions", "mcp_servers", "front_matter_v2"]
```

**How it works**:

1. Consumer declares `kiro-cli = { version = "2.8.0" }`.
2. Combobulate resolves: "2.8.0 falls in `>=2.0.0, <3.0.0` → format generation 2."
3. Assets declaring `harness_formats: { kiro-cli: ">=2" }` are eligible.
4. Assets declaring `harness_formats: { kiro-cli: ">=3" }` are NOT eligible (skipped).
5. The generation-2 transform is selected for neutral → Kiro CLI output.

**Shared output paths (the `.kiro/` conflict)**:

Kiro IDE and Kiro CLI both read from `.kiro/agents/`. When both are declared:

- If both resolve to generation 3 → one file written, both variants satisfied.
- If they resolve to different generations (IDE=gen3, CLI=gen2) → conflict:
  - If the agent uses only gen-2-compatible capabilities → write gen 2 format (lowest
    common denominator). Both variants can read it.
  - If the agent requires gen-3-only capabilities (inline permissions, MCP embedding) →
    hard stop: "Agent 'security-auditor' requires gen 3 capabilities (inline_permissions)
    but kiro-cli 2.8.0 is gen 2. Either upgrade kiro-cli to v3+ or exclude this agent from
    kiro-cli."

**Why semver in consumer config, generation internally**:

- Consumers know their product version (`kiro --version`). They don't know or care about
  combobulate's internal generation numbers.
- Upstream authors target format generations (stable, combobulate-owned identifiers) rather
  than chasing moving product release numbers.
- Combobulate owns the mapping and ships updated maps with each release.

If `version` is omitted, combobulate assumes latest known format generation. Explicit
versioning is recommended for stability.

### Asset Version Constraints

In the neutral format, upstream authors target **format generations** — combobulate-owned
integers that provide a stable target independent of IDE patch releases:

```yaml
name: security-auditor
description: Reviews code for security vulnerabilities

instructions: |
  You are a security-focused code reviewer...

tools:
  categories: [read, search]

# Target format generations (stable, combobulate-owned)
harness_formats:
  kiro: ">=3" # Requires Kiro format generation 3+
  cursor: ">=1" # Works with any Cursor format generation
  copilot: ">=2" # Requires Copilot format generation 2+
```

In native mode, format generation is declared per source:

```yaml
name: kiro-spec-writer

native:
  kiro:
    source: agents/kiro/v3/spec-writer.md
    destination: .kiro/agents/spec-writer.md
    format: 3 # This file is Kiro format generation 3
  kiro_legacy:
    source: agents/kiro/v2/spec-writer.md
    destination: .kiro/agents/spec-writer.md
    format: 2 # Fallback for Kiro format generation 2
```

### Resolution Rules

During sync, combobulate resolves format compatibility:

1. Read consumer's declared harness semver from `.combobulate.toml`.
2. Map it to a format generation using the internal format generation map.
3. For each asset targeting that harness, check its `harness_formats` constraint against
   the resolved generation.
4. If constraint satisfied → include in sync plan.
5. If constraint NOT satisfied → skip silently (the asset isn't for this consumer).
6. If multiple native sources match (e.g., both `format: 3` and `format: 2` are declared
   for kiro) → pick the highest format generation that the consumer's resolved generation
   satisfies.

**Hard stop cases**:

- An upstream with `enforce` permission distributes an agent requiring format generation 3,
  but the consumer runs Kiro 0.9.0 (which maps to generation 2). The asset is skipped, but
  `check` reports: "Upstream 'org-platform' requires agent 'security-auditor' (enforce), but
  it needs Kiro format >=3 (Kiro >=1.0.0) and you declared Kiro 0.9.0 (format 2). Upgrade
  your harness or adjust your configuration."

### Upstream Directory Convention

The upstream asset layout supports format-generation directories under harness-native paths:

```
.combobulate/assets/agents/
├── neutral/
│   └── code-reviewer.yaml           # harness_formats declared in YAML
├── kiro/
│   ├── gen2/                         # Kiro format generation 2 agents
│   │   └── spec-writer.md
│   └── gen3/                         # Kiro format generation 3 agents
│       └── spec-writer.md
└── cursor/
    └── pair-programmer.mdc           # No generation subdirectory = latest
```

Generation subdirectories are optional. If absent, the asset is assumed to target the latest
format generation. When present, combobulate matches the consumer's resolved generation
against available directories and picks the highest compatible match.

### Transform Versioning Interaction

Neutral-format transforms are also keyed by format generation. A generation-3 Kiro transform
produces different output than a generation-2 transform from the same neutral source. The
transform is selected based on the consumer's resolved generation (which came from their
declared IDE semver):

```
neutral/code-reviewer.yaml
  + consumer declares kiro 1.0.0 → resolves to generation 3
  → generation-3 kiro transform applied
  → output: .kiro/agents/code-reviewer.md (generation 3 format)

neutral/code-reviewer.yaml
  + consumer declares kiro 0.9.0 → resolves to generation 2
  → generation-2 kiro transform applied
  → output: .kiro/agents/code-reviewer.md (generation 2 format)
```

If no transform exists for the consumer's resolved generation → skip with advisory ("no Kiro
generation 2 transform available for this agent; upgrade to Kiro >=1.0.0 or use a native
gen2 source").

## Scope

**In scope**:

- Workspace-level agent definitions (files in the repo, per-harness locations)
- Neutral → harness-specific transforms
- Native harness-specific distribution (in-place)
- AGENTS.md section management with identifier scheme
- Surfacing ownership ("this file is managed by combobulate")
- Harness version targeting (semver constraints on assets and transforms)

**Out of scope (for now)**:

- Global/user-level agent changes (`~/.kiro/agents/`, `~/.cursor/`, etc.) — too invasive,
  unclear permission model for machine-level files. Revisit later.
- CLAUDE.md management — Claude Code uses its own agent definition system. Text editing and
  enablement of arbitrary markdown is out of scope. Later: detect required text and prompt the
  user to add, bypass, or remove it. Don't attempt automated CLAUDE.md edits.
- Template engines (Jinja, Handlebars) — deferred until need is demonstrated.

## Propagation Strategy: In-Place Edits

**Decision: all agent files are written directly to their harness-expected locations.**

No `.combobulate.d/` staging folder. No symlinks. No copy step. Combobulate writes (or
edits) the actual files where the harness expects them:

- Kiro agents → `.kiro/agents/<name>.md`
- Cursor agents → `.cursor/agents/<name>.mdc`
- Copilot instructions → `.github/instructions/<name>.instructions.md`
- AGENTS.md → sections edited in-place at repository root
- Windsurf → `.windsurfrules` content managed in-place

**Rationale**:

- Cleaner repo — no intermediate directories that need explaining.
- Harnesses read from their expected locations; symlinks add fragility (Windows compat,
  git behavior, IDE indexing).
- Ownership is surfaced via management markers in the files themselves, not via directory
  convention.

**Ownership surfacing**: every managed file includes a marker (HTML comment or front-matter
field) identifying it as combobulate-managed:

```markdown
<!-- combobulate:managed upstream=org-platform agent=security-auditor -->
```

Or in YAML front-matter:

```yaml
# combobulate: { managed: true, upstream: org-platform, agent: security-auditor }
```

Users and tooling can detect managed files by grepping for `combobulate:managed`. `sync`
refuses to overwrite a file that lacks this marker unless the upstream has `override`
permission (prevents clobbering human-authored files).

## Harness Format Comparison

### Kiro (IDE and CLI)

- **Location**: `.kiro/agents/<name>.md` (workspace only — global out of scope)
- **Variants**: Kiro IDE and Kiro CLI share the `.kiro/` directory but differ in format
  support. Kiro CLI v2 supports JSON agent definitions and agent types that were removed
  in CLI v3. Kiro IDE launched with v3-equivalent format only.
- **Format (gen 3)**: Markdown with YAML front-matter — categories, inline permissions, MCP
  server embedding.
- **Format (gen 2, CLI only)**: JSON agent definitions, explicit agent types, basic tool
  lists. Still reads from `.kiro/agents/` but expects different schema.
- **Agent identity**: One file per agent, file name is the agent name
- **Instructions**: Markdown body is the system prompt (gen 3); JSON `prompt` field (gen 2)
- **Tool access (gen 3)**: Category tags in front-matter (`tools: [read, write, shell]`).
  Coarse categories — new tools auto-inherit.
- **Tool access (gen 2)**: Explicit tool lists in JSON.
- **Permissions (gen 3)**: Inline permission rules with match patterns and effects.
- **MCP servers (gen 3)**: Embedded inline in the agent definition.
- **Multi-agent**: Each file is a separate agent; they appear in an agent selector UI.
- **Key differentiator**: Two variants sharing a directory but with generation-dependent
  format support. Category-based tool access (gen 3), inline permissions, MCP embedding.

### Cursor

- **Location**: `.cursor/agents/<name>.mdc`
- **Format**: MDC (Markdown Content) with YAML front-matter
- **Agent identity**: One `.mdc` file per agent
- **Instructions**: Markdown body below front-matter
- **Tool access**: Granular per-tool control in front-matter under a `tools:` key with nested
  objects (`search: { codebase: true, web: false }`, `edit: { delete_file: false }`,
  `run: { terminal: true }`). Individual tools are named and toggled.
- **Actions**: Behavioral flags like `auto_apply_edits`, `auto_run`, `auto_fix_errors`
  controlling how autonomous the agent is.
- **Model selection**: Front-matter specifies which model the agent uses
  (e.g., `model: gemini-2.5-pro`).
- **Integrations**: MCP server access declared per-server under `integrations:` key.
- **Key differentiator**: Per-tool granular toggles, behavioral autonomy flags, explicit model
  selection, and the `.mdc` extension.

### GitHub Copilot

- **Location (instructions)**: `.github/copilot-instructions.md` (repo-wide),
  `.github/instructions/<name>.instructions.md` (path-specific)
- **Location (agents)**: `AGENTS.md` anywhere in the directory tree (nearest wins)
- **Format**: Plain Markdown (no front-matter for AGENTS.md), or Markdown with `applyTo`
  front-matter for path-specific instructions
- **Agent identity**: AGENTS.md is a single monolithic file — no per-agent separation. Custom
  "agents" are defined as sections within the file or via the `.instructions.md` pattern.
- **Instructions**: The entire file body is instructions. Sections are conventional headings.
- **Tool access**: NOT declared in the file. Copilot's tool access is controlled externally
  by the platform, not by the instruction file.
- **Path scoping**: `applyTo` front-matter with glob patterns determines which files/directories
  the instructions apply to. This is unique to Copilot.
- **Hierarchy**: Nearest AGENTS.md in directory tree takes precedence — enables per-directory
  overrides in monorepos.
- **Key differentiator**: No tool access control in the file itself, glob-based path scoping,
  directory-tree proximity resolution, and the monolithic single-file convention.

### Claude Code

- **Location**: `.claude/agents/<name>.md` (Claude Code's own agent definitions)
- **Format**: Markdown (Claude Code has its own agent definition format separate from CLAUDE.md)
- **Agent identity**: One file per agent in `.claude/agents/`
- **Scope note**: CLAUDE.md is NOT managed by combobulate. It's a project context file, not
  an agent definition. Claude Code's dedicated agent definitions in `.claude/agents/` are
  the correct target for agent distribution.

### Windsurf (Cascade)

- **Location**: `.windsurfrules` at workspace root (always-on rules)
- **Format**: Plain text/Markdown
- **Agent identity**: Single agent (Cascade). No multi-agent concept in the file.
- **Instructions**: The `.windsurfrules` file is injected into every Cascade prompt as
  persistent context.
- **Tool access**: Not file-controlled. Cascade's capabilities are platform-managed.
- **Key differentiator**: Single flat file, no front-matter, no hierarchy, no multi-agent.
  Simplest format but least expressive.

### AGENTS.md (Linux Foundation / Agentic AI Foundation standard)

- **Location**: Repository root (primary), can also exist at subdirectory level
- **Format**: Plain Markdown with conventional sections (no formal schema)
- **Identity**: Vendor-neutral project context read by 28+ tools natively.
- **Key differentiator**: Describes the repo, not an agent persona. Complementary to
  harness-specific agent definitions.

## Semantic Mapping Table

| Concept                 | Kiro IDE (gen 3)        | Kiro CLI v2 (gen 2) | Kiro CLI v3 (gen 3)     | Cursor                     | Copilot                    | Claude Code         | Windsurf        |
| ----------------------- | ----------------------- | ------------------- | ----------------------- | -------------------------- | -------------------------- | ------------------- | --------------- |
| File location           | `.kiro/agents/`         | `.kiro/agents/`     | `.kiro/agents/`         | `.cursor/agents/`          | `.github/` or root         | `.claude/agents/`   | Root            |
| File format             | Markdown + front-matter | JSON                | Markdown + front-matter | MDC + front-matter         | Markdown                   | Markdown            | Plain text      |
| Multi-agent support     | Yes (one file each)     | Yes (one file each) | Yes (one file each)     | Yes (one file each)        | Sections in one file       | Yes (one file each) | No              |
| System prompt           | Markdown body           | JSON `prompt` field | Markdown body           | Markdown body              | Markdown body              | Markdown body       | Entire file     |
| Tool access control     | Category tags + perms   | Explicit tool list  | Category tags + perms   | Per-tool toggles           | None (external)            | TBD                 | None (external) |
| Agent types             | No                      | Yes (removed in v3) | No                      | No                         | No                         | No                  | No              |
| Model selection         | No                      | No                  | No                      | Yes (front-matter)         | No                         | No                  | No              |
| Autonomy flags          | No                      | No                  | No                      | Yes (`auto_apply_edits`)   | No                         | No                  | No              |
| MCP/integration control | Inline in agent def     | No                  | Inline in agent def     | `integrations:` key        | No                         | No                  | No              |
| Permission restrictions | Inline match patterns   | No                  | Inline match patterns   | Tool toggle (deny by omit) | No                         | No                  | No              |
| File extension          | `.md`                   | `.json`             | `.md`                   | `.mdc`                     | `.md` / `.instructions.md` | `.md`               | no extension    |

## AGENTS.md Section Management

AGENTS.md is a monolithic markdown file read by many tools. Combobulate needs to manage
sections within it without owning the entire file. This requires an identifier scheme for
section boundaries.

### Section Identifiers

Combobulate uses HTML comment markers to delimit managed sections:

````markdown
# AGENTS.md

## Project Context

This is a Python backend service using FastAPI...
(human-authored, not managed by combobulate)

<!-- combobulate:section id="security-boundaries" upstream="org-security" -->

## Security Boundaries

- Never commit secrets or .env files
- Never modify authentication middleware without review
- Never disable security linting rules
<!-- combobulate:end id="security-boundaries" -->

<!-- combobulate:section id="build-commands" upstream="org-platform" -->

## Build and Test Commands

```bash
uv sync && uv run pytest
cargo build --workspace
```
````

<!-- combobulate:end id="build-commands" -->

## Local Development Notes

(human-authored, not managed by combobulate)

````

### Section Management Rules

1. **Sections are identified by `id` attribute** — unique within the file. The `id` is
   derived from the agent/asset name in the upstream.
2. **Content between markers is fully owned by combobulate** — overwritten on sync without
   merge. Consumer edits between markers will be lost.
3. **Content outside markers is untouched** — combobulate never modifies human-authored
   sections.
4. **Section ordering is stable** — new sections are appended at end. Existing sections
   stay in their current position (consumers can reorder by moving the marker blocks).
5. **Drift detection operates per-section** — only managed sections are compared against
   upstream state. Human sections are invisible to drift.
6. **Removal is clean** — divesting an upstream removes its sections (markers + content)
   and leaves the rest intact.

### Cross-Identifiers

When the same logical agent exists across AGENTS.md (as a section) and other harness files
(as standalone files), they share a cross-identifier:

```yaml
# In the neutral agent definition
name: security-auditor
agents_md_section_id: "security-boundaries"  # Links to the AGENTS.md section
````

This allows combobulate to track that the Kiro file at `.kiro/agents/security-auditor.md`
and the AGENTS.md section `security-boundaries` are manifestations of the same logical agent
— useful for conflict detection and coordinated updates.

## Transformation Challenges

### 1. Lossy Transforms (capabilities that don't exist in the target)

- **Kiro → Copilot**: Kiro has tool access categories and inline permissions. Copilot has
  neither. The transform drops this information and emits advisory comments.
- **Cursor → Kiro**: Cursor has `auto_apply_edits` and model selection. Kiro has neither as
  agent-level config. These become advisory comments or are dropped.
- **Any → Windsurf**: Almost everything beyond raw instructions is lost. Windsurf's format
  carries no structured metadata.

### 2. Structural Divergence (single-agent vs. multi-agent)

- Distributing 5 agents to AGENTS.md → 5 managed sections with distinct identifiers.
- Distributing to Windsurf → all agent instructions concatenated into `.windsurfrules`
  with section markers separating them.
- Each harness with multi-agent support (Kiro, Cursor, Claude Code) → one file per agent.

### 3. Tool Access Semantic Gap

- Kiro: "This agent gets the `shell` category" (coarse, extensible)
- Cursor: "This agent gets `run.terminal: true` but `edit.delete_file: false`" (granular, static)
- Mapping uses a compatibility matrix. The neutral format's two-tier model (categories +
  granular) allows each transform to pick the appropriate representation.

### 4. Permission Model Translation

- Kiro: `capability: shell, effect: ask, match: ["rm *"]` — pattern-based gating
- Cursor: `run.terminal: false` — binary toggle, no pattern matching
- Copilot/Windsurf: No in-file permission model at all

An upstream that distributes "this agent can run shell commands but must ask before rm" can
express this precisely in Kiro, approximately in Cursor (disable terminal entirely or enable
it fully), and not at all in Copilot/Windsurf.

## Authoring Modes

### Mode 1: Neutral Format (transform-based)

The combobulate-native agent definition is a YAML superset that maps high-level concepts
to a shorthand representation, with per-harness granular overrides available:

```yaml
# combobulate agent definition (neutral format)
name: security-auditor
description: Reviews code for security vulnerabilities and compliance issues

instructions: |
  You are a security-focused code reviewer...

# High-level tool access (shorthand that maps to all harnesses)
tools:
  categories: [read, search] # Coarse: maps to Kiro categories, Cursor search.* toggles
  deny: [shell, file_write] # Coarse deny: disables shell/write across all harnesses
  restrictions: # Fine-grained: Kiro pattern matching, advisory elsewhere
    - capability: read
      effect: deny
      match: [".env*", "credentials*"]

# Per-harness overrides (granular control where the shorthand isn't enough)
harness_overrides:
  cursor:
    tools:
      edit:
        edit_and_reapply: false
        delete_file: false
      run:
        terminal: false
    actions:
      auto_apply_edits: false
      auto_run: false
  kiro:
    mcp_servers:
      - name: semgrep

# Autonomy defaults (Cursor concept primarily, advisory elsewhere)
autonomy:
  auto_apply_edits: false
  auto_run: false

# MCP server requirements (provisioned per Capability Provisioning use case)
mcp_servers:
  - name: semgrep
    required: true

# AGENTS.md section configuration
agents_md:
  section_id: "security-review"
  heading: "Security Review Guidelines"

# Metadata
version: "1.0"
```

**When to use**: The agent's core behavior is harness-independent. One source of truth,
each harness gets a "best effort" representation with optional per-harness tuning via
`harness_overrides`.

### Mode 2: Harness-Native Format (direct distribution)

For agents deeply tied to a specific harness, the upstream authors the native file directly.
Combobulate distributes it in-place with only management markers injected:

```yaml
name: kiro-spec-writer
description: Specialized agent for Kiro's spec-driven development workflow

native:
  kiro:
    source: agents/kiro/spec-writer.md
    destination: .kiro/agents/spec-writer.md
  cursor:
    source: agents/cursor/spec-writer.mdc
    destination: .cursor/agents/spec-writer.mdc

version: "1.0"
```

**Key properties**:

- Source file IS the output (plus management marker injection).
- No lossy transform — pixel-perfect control.
- Each harness independently authored. No single source of truth across harnesses.
- An agent can have native sources for some harnesses and fall back to neutral transform
  for others.

### Mode 3: Hybrid (neutral + per-harness overrides)

Author in neutral format but provide hand-crafted override files for specific harnesses:

```yaml
name: code-reviewer
instructions: |
  You review pull requests...
tools:
  categories: [read, search]

overrides:
  kiro:
    source: agents/kiro/overrides/code-reviewer.md
    strategy: replace
```

When processing for Kiro: use the override file. For all other harnesses: use the neutral
transform.

### Adopted External Formats

Combobulate ingests existing agent definitions without requiring conversion:

- **AGENTS.md**: Managed via section markers (see above). Not replaced wholesale.
- **`.cursorrules` / `.windsurfrules`**: Distributed directly to consumers using those harnesses.
- **Existing `.kiro/agents/*.md`**: Distributed as-is to other Kiro projects.

Principle: **don't force authors to rewrite working configurations.**

## Permission Constraints on Agent Distribution

| Permission Action | What it allows                                                  |
| ----------------- | --------------------------------------------------------------- |
| `read`            | Consumer can view what agents the upstream offers (catalog)     |
| `suggest`         | Upstream can recommend agents; consumer must manually accept    |
| `supply`          | Upstream can provision agents that don't conflict with existing |
| `enforce`         | Upstream can require agents exist; `check` fails if missing     |
| `override`        | Upstream can replace consumer's existing agent of same name     |

**Clobbering protection**: `sync` refuses to overwrite a file lacking the
`combobulate:managed` marker unless the upstream has `override` permission. This prevents
accidentally replacing a human-authored agent with an upstream's version.

**Agent capability requirements** interact with external permissions:

- Agent declares it needs `shell` access → combobulate checks the consumer's permission state.
- If requirements exceed current permissions → advisory, permission patch proposal, or hard
  stop (depending on upstream's grant level on the `permissions` scope).

## Resolved Design Decisions

1. **In-place file edits only** — no `.combobulate.d/` folder, no symlinks, no copy step.
   Files are written directly where harnesses expect them. Ownership surfaced via management
   markers in the files themselves.

2. **Global agent changes out of scope** — modifying `~/.kiro/agents/` or other user-level
   locations is not addressed. Workspace-level only for now.

3. **CLAUDE.md not managed** — Claude Code has its own agent definition system at
   `.claude/agents/`. CLAUDE.md is project context, not an agent definition. Combobulate
   doesn't attempt text editing of CLAUDE.md. Later: detect required text and prompt user
   to add, bypass, or remove. No automated edits.

4. **AGENTS.md supported via section markers** — HTML comment identifiers delimit managed
   sections. Cross-identifiers link sections to their corresponding per-harness files.

5. **Three authoring modes coexist** — neutral, native, hybrid. Per-agent choice.

6. **Neutral format uses shorthand + per-harness overrides** — high-level tool categories
   map across harnesses. `harness_overrides` section provides granular per-harness tuning
   without leaving the neutral file.

7. **Native mode preserves source exactly** — only management markers injected.

8. **Lossy transforms emit advisory comments** — HTML comments document what was lost.

9. **Transforms versioned per harness** — independent evolution.

10. **Consumer can opt out per-harness per-agent** — selective exclusion.

11. **Templating deferred** — simple variable substitution only (`{{upstream}}`, `{{version}}`).

12. **Permission model gates distribution AND capability requirements** — both validated
    during sync.

13. **Harness version targeting is mandatory for native assets** — native files live in
    version-specific directories or declare version constraints. Neutral assets declare
    `harness_versions` constraints. Consumers declare their harness version in
    `.combobulate.toml`. Incompatible assets are skipped; enforced assets that can't be
    satisfied produce a hard stop with upgrade guidance.

14. **Agents support Variants like any asset** — an agent may ship `light`/`normal`/`full`
    renderings (condensed instructions, fewer examples) and harness-focused named variants,
    declared in sidecar metadata per the Upstream Asset Layout draft. Variant selection is
    orthogonal to Format Generation: the variant picks the content, the generation picks
    the output format. Context-constrained consumers trade agent capability for context
    budget explicitly.

## Open Questions

- Should `harness_overrides` in neutral format support conditional instructions? (e.g., "this
  paragraph only for Kiro") — or is hybrid mode (full file override) the answer?
- How do agent updates interact with consumer customizations to the same file? (Consumer
  edited below the management marker in a Kiro agent file — does sync clobber it?)
- What's the extensibility story for new harnesses? (Plugin/adapter? Configuration-driven
  transform definitions?)
- For AGENTS.md sections: what if the consumer reorders sections and the upstream adds a new
  one? (Append at end is safe, but what about deterministic ordering preferences?)
- How granular should harness version constraints be? (Major only? Major.minor? Should
  combobulate track harness release cadences to warn about EOL versions?)

## Relationship to Other Use Cases

- Agent definitions may declare MCP server dependencies → Use Case: Capability Provisioning
- Tool access restrictions relate to → Use Case: External Permission Gates
- Conflicts when two upstreams target the same agent name/section → Use Case: Conflict Detection
- The transform pattern parallels → Use Case: Hook Definition Transformation
- AGENTS.md as project context is complementary to (not replaced by) agent distribution
