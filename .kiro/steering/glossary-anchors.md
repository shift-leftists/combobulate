---
title: Glossary Anchors
description: "The project glossary: established anchors combobulate leans on, coined contracts it defines, and the docstring rules that bind code to both"
category: semantic-anchors
tags:
inclusion: always
version: 1.0.0
---

## Core Principle

**Code and steering name glossary terms; this glossary carries each coined term's body.** An
established anchor (uv workspaces, TOCTOU) activates knowledge the model already has — name
it and state only the delta. A coined contract (Ensure Assessment, Grant Ladder) activates
nothing on its own — per the Iron Rule in `semantic-anchors/semantic-contracts-for-kiro.md`,
its definition
must live in-repo. This file is that in-repo body: every coined term below is defined here
compactly, with the steering draft that carries its full specification.

Docstrings are the neural paths from code back to these concepts. A module that implements
the Ensure Assessment and names it activates the whole concept — its classifications, its
statelessness, its divestment warnings — for every future reader and model touching that
code. A module that paraphrases it ("compares expected and actual config") activates
nothing and invites drift.

## RULES

You MUST follow these rules in all module and function docstrings, and in steering prose:

1. A module docstring MUST name, in exact glossary casing, every glossary concept the
   module implements or materially participates in.

2. A function docstring MUST use the glossary term for any concept it touches, and MUST
   NOT paraphrase or redefine the term — name it, then state only this function's delta
   or role within it.

3. You MUST NOT introduce a synonym for a glossary term. If a new concept needs a name,
   add it to this glossary first (established anchors pass the Anchor Validity Test;
   coined terms get a local definition here).

4. You MUST NOT use a Retired Term (final section) in code, docstrings, or new steering,
   except in an explicit negation that records the rejection ("there is no lockfile") or
   in the historical rationale documents that explain a replacement.

5. Deterministic content (BOB code numbers, schema field names, exit codes) MUST stay
   written out where tools verify it — never reduced to a bare glossary reference.

## Established Anchors

Recognition verified against the authoring model (2026-08-09), evaluated against the
Semantic Anchors catalog. Name these bare; state only the delta. Catalog categories with
no fit here (storytelling, psychology, pedagogy, business strategy) were reviewed and
excluded.

### Product and architecture anchors

| Anchor | Used for | Delta |
| --- | --- | --- |
| uv workspaces | Multi-root layout: `members`/`exclude` globs, per-member config | Root also carries a catalog of upstream definitions; entries are inert until a member opts in by name |
| Package-manager dependency resolution | Tag rules (`requires`, `conflicts_with`) at bootstrap and selection | Applied to configuration concepts, not software packages; conflicts hard-stop with diagnostics, never auto-resolve |
| Shift Left | The product thesis: catch configuration issues before CI/production | — |
| Single Source of Truth (SSOT) | The "Declare Once" rule: every fact has exactly one home | See architecture-overview for the fact→home table |
| Hexagonal Architecture | Harness adapters: neutral core, per-harness ports/adapters for placement, format, permissions | Adapters are output-side only; there is no inbound port from a harness |
| Unix philosophy | CLI behavior: silent success, meaningful exit codes (0/1/2), composable with pre-commit/prek/CI | Exit-code table in usage.md stays written out (deterministic) |
| Twelve-Factor App (config factor) | Credentials from environment at time of use; no secrets in state or config | Applies to combobulate itself AND is enforced on distributed assets (inline secrets are validation errors) |
| Principle of least privilege / deny-by-default | Grant Ladder, `min()` effective permission, absolute deny rules | Deny is the consumer's veto: unoverridable at any grant |
| Defense in depth | Security Model's layered controls (transport, parser, write-path, grants, gates) | — |
| STRIDE | Threat-model vocabulary in the Security Model draft | Organized by adversary and RCE Tier rather than by STRIDE category |
| OWASP Top 10 | Baseline for `practices/security/` content | — |
| TOCTOU | Why apply writes only from the frozen plan | Mitigated architecturally, not cryptographically — there is no digest record |
| Prompt injection | Threat class for distributed steering/agent content (RCE Tier 3) | Controls are provenance and review; content is never scanned |
| Billion laughs | Parser hardening: YAML anchors/aliases disabled, depth limits | — |
| Postel's Law | **Explicitly rejected** for parsers: duplicate keys, unknown fields, and ambiguity are errors | Strictness is the point — lenient parsing is attack surface |
| Fallacies of Distributed Computing | Cooldown, gate fail-open/fail-closed, staleness vs. drift split, offline-first assessment | — |
| Idempotency | Sync: second run with no upstream changes writes nothing, reports nothing | — |
| Deep Modules (Ousterhout) | Content-Kind Dispatch: adding an asset type requires no pipeline changes | — |
| EARS, C4, ADR | Spec workflow, via the Kiro Spec contracts in `semantic-anchors/semantic-contracts-for-kiro.md` | — |

### Engineering practice anchors (steering-reduction targets)

These anchor the `practices/` and `code-formatting/` files we own; each names the method a
file currently spells out in prose. The last three are tool/guideline anchors verified by
the authoring model though absent from the external catalog.

| Anchor | Anchors the content of | Delta to keep |
| --- | --- | --- |
| Conventional Commits | `practices/workflows/git-commit-standards.md` | House scopes list, if any |
| SemVer | `practices/workflows/semantic-versioning-standards.md` | Pre-1.0 policy |
| Testing Pyramid | `practices/testing/testing-best-practices.md` | Rust test placement (`#[cfg(test)]`), "don't over-test" |
| Red-Green TDD, Property-Based Testing, Test Doubles (Meszaros) | testing practices vocabulary | proptest for pipeline invariants (Idempotency, Selection Algebra) |
| Code Smells (Fowler), SOLID SRP, KISS, Law of Demeter, Single Level of Abstraction | `practices/code-quality/code-review-standards.md` | House naming rules |
| Twelve-Factor App (config, logs factors) | `practices/workflows/environment-config.md`, logging standards | Sensitive-field redaction list stays written out (deterministic) |
| DRY, YAGNI | General code-quality vocabulary | — |
| Rust API Guidelines | `code-formatting/languages/rust-formatting.md` | House choices only (module layout, error crate selection) |
| rustfmt (default config) | Rust formatting mechanics | Any non-default rustfmt.toml keys stay written out |
| Clippy (default lint set) | Rust idiom enforcement | Allowed/denied lint deltas stay written out |

### Reduction Status

Anchor-based reduction applies only to files we own — **managed files are upstream-owned
and are never reduced locally**; editing them creates drift. A `sha:` frontmatter field
marks a file as managed, but its absence is NOT proof of local ownership (managers
sometimes omit it) — confirm ownership before reducing anything under `practices/` or
`code-formatting/`. For managed files the levers are upstream: reduce there, or request a
`light` Variant and select it in the consumer config.

| File(s) | Status |
| --- | --- |
| `practices/testing/testing-best-practices.md` (managed; sha missing) | Managed in practice despite absent `sha:` — reduced once in error, restored verbatim. Upstream/Variant path only |
| `project.md`, `usage.md` (unmanaged) | Already anchor-conformant; house contracts + deterministic tables, nothing left to name away |
| `use-cases/*.md`, `drafts/*.md` (unmanaged) | Tier 3 design content — the content IS the signal; not reduction targets |
| `git-commit-standards.md`, `semantic-versioning-standards.md` (managed) | Tier 1 candidates (Conventional Commits / SemVer) — reduce upstream or via `light` Variants |
| `workflows/logging-standards.md` + `code-quality/logging-standards.md` (managed) | Near-duplicates (~920 lines) — flag to the upstream for merge; anchor: Twelve-Factor logs |
| `security-best-practices.md`, `code-review-standards.md`, `error-handling-standards.md`, `environment-config.md` (managed) | Tier 2 candidates (OWASP Top 10; smells/SOLID; Twelve-Factor config) — upstream/Variant path |
| `rust-formatting.md` (managed, ~1,520 lines) | Largest candidate (Rust API Guidelines + rustfmt + Clippy) — upstream/Variant path |
| `persistent-planning.md`, `tasks-md-structure.md` (managed) | Tier 3 house conventions; stay written out |

## Project Contracts

Coined terms. Compact body here; full specification in the named steering document. Use
the exact casing shown.

### Pipeline and assessment

- **Plan/Apply Separation** — planning is read-only and produces a complete, frozen
  description of what would change; sync, check, and dry-run consume the same plan object
  and differ only in what they do with it; apply writes only from the frozen plan and
  never re-reads sources. (project.md; usage.md)

- **Ensure Assessment** — recompute expected state from consumer config + upstream
  declarations on every run and classify the working tree against it; no record of what
  was previously applied exists anywhere. (usage.md `check`; architecture-overview)

- **Classification** — the four Ensure Assessment verdicts: **satisfied**, **unapplied**
  (sync will apply), **orphaned** (managed content the current resolution no longer
  produces; early-warned divestment candidate), **deprecated** (upstream-scheduled
  removal, warned before it orphans). (architecture-overview)

- **Selection Algebra** — `effective = (base | include) − exclude`; exclusion always wins;
  `base` comes from preset, include-only, or exclude-only context. (usage.md)

- **Content-Kind Dispatch** — the pipeline routes on declared content properties (source
  format, output format, Application Mode), never on asset type. (project.md)

- **Application Mode** — how an asset lands: overwrite, patch, or mutation. (project.md)

### Trust

- **Grant Ladder** — `read < suggest < supply < enforce < override`, granted per scope per
  upstream. (agent-definition-distribution permission table)

- **Effective Permission** — `min(consumer_grant, upstream_request)`, with Deny Rules
  absolute over everything. Excess upstream requests are inert and reported.
  (consumer-configuration)

- **Workspace Catalog** — root-config registry of upstream definitions; inert until a
  member opts in via `catalog = "name"`. (consumer-configuration)

- **Grant Ceiling** — catalog grants are maxima: members may narrow, never widen; widening
  requires a root-config change. (consumer-configuration)

### Assets and placement

- **Asset** — any distributable configuration artifact: steering, hooks, skills, MCP
  server configs, agent definitions, assertions. (project.md)

- **Tag** — flat selection label on assets; Tag Rules add requires/conflicts semantics.
  Replaces the retired "features" concept. (bootstrap-configuration-relationship)

- **Authoring Modes** — **neutral** (one source, transformed per harness), **native**
  (harness-exact file, distributed verbatim plus Managed Marker), **hybrid** (neutral base
  with per-harness override files). (agent-definition-distribution; upstream-asset-layout)

- **Format Generation** — combobulate-owned integer naming a harness's config format era;
  consumer SemVer maps to a generation via a shipped map. (agent-definition-distribution)

- **Variant** — an alternative hand-authored rendering of one logical asset for context
  management: the capability ladder `light < normal < full` (reduced capability at
  reduced context cost) plus explicitly-selected harness-focused variants. Preference
  resolves through the Override Cascade; fallback walks the ladder toward `normal`, never
  onto named variants; the Managed Marker records the applied variant.
  (upstream-asset-layout)

- **Managed Marker** — in-file provenance (`combobulate:managed`, managed section markers)
  identifying combobulate-placed content; the ONLY mechanism for discovering it — there is
  no inventory. (agent-definition-distribution; security-model)

- **Override Cascade** — per-key consumer overrides: file entry > directory entry (longest
  prefix) > tag expression > source metadata; trust never moves through it.
  (consumer-configuration)

- **Redaction** — a committed consumer deviation on a distributed text-content asset:
  an exact-match span of the resolved upstream content removed or replaced in the applied
  copy. Anchored to the source exactly once; hard-fails when it no longer applies (BOB230/
  BOB231). Expected state includes redactions, so a redacted file is satisfied, never
  drift. The whole-file analog of a Pin. (consumer-configuration Override Cascade)

### Assertions

- **Assertion** — a live predicate over a consumer-owned file: `value`, `contains`,
  `contains_element`, `exists`, or `lines`; exactly one per entry. (config-assertion)

- **List Element Identity** — how dict-list elements are matched: per-assert `match_by` >
  asset `[list_keys]` > built-in map; unresolvable identity is a validation error.
  (config-assertion)

- **File-State Assertion** — `[[require_file]]` present/absent (empty allowed); absence
  violations are never auto-deleted; file state also gates other configuration via
  `when = { file_exists | file_absent }`. (config-assertion)

- **Pin** — a committed consumer record that a value is deliberately local; never
  overwritten at any grant; reports BOB702 (visible, non-failing) instead of drift. A Pin
  records a decision; a suppression hides a finding. (consumer-configuration resolutions)

### Sync dynamics

- **Cooldown** — per-upstream minimum interval between fetches/syncs; `--force` bypasses
  the cooldown only, never validation or confirmation. (cooldown-gated-sync)

- **Advisory** — upstream urgency signal in `advisories.toml` with the **Severity Ladder**
  `info < recommended < urgent < blocking`, capped by grant and consumer gate config;
  satisfied by state (scoped Ensure Assessment passes), not by history.
  (cooldown-gated-sync)

- **Gate** — `combobulate gate`: a fast, offline, scoped Ensure Assessment run from
  harness hooks/pre-commit; blocks agent work while a blocking Advisory is active;
  fail-open by default. (cooldown-gated-sync)

- **Divestment** — first-class clean removal of adopted configuration, dependency-aware,
  always preceded by orphaned/deprecated warnings from check. Asserted keys are never
  divested. (project.md; config-assertion)

### Security

- **Executable Asset Class** — hooks, MCP server configs, and permission-embedding agents:
  minimum `supply` grant, never auto-accepted, statically linted, re-confirmed on any
  change, eagerly divested. (security-model)

- **RCE Tiers** — execution-proximity ranking of assets: hooks (direct) > MCP configs
  (arranged) > steering/agents (persuasion) > external permission files (guardrail
  modification) > the tool itself. (security-model)

- **Stateless Assessment** — the security framing of Ensure Assessment: nothing to poison,
  tamper evidence via recomputation, a fresh clone reaches identical conclusions.
  (security-model)

### Diagnostics

- **BOB Code** — stable `BOB###` diagnostic identity, 100-block per subsystem, append-only
  forever. A **Finding** carries code, severity, target, an apply-ready **Fragment**
  rendered from the plan, and a **Remediation** command. Suppression is by code + narrowest
  scope; BOB8xx security lints and BOB503 blocking advisories are unsuppressible.
  (diagnostics)

## Docstring Examples

```rust
// Before (activates nothing):
//! Compares expected and actual configuration and reports differences.

// After (names the contracts; states only this module's role):
//! Ensure Assessment over a single workspace root: computes Classifications
//! (satisfied / unapplied / orphaned / deprecated) from the frozen plan and
//! the working tree. Discovery of combobulate-placed content is by Managed
//! Marker only.
```

```rust
// Before (redefines a term, drifts from the spec):
/// Checks whether the upstream is allowed to write this file by comparing
/// the trust levels and picking the smaller one.

// After (names Effective Permission; delta only):
/// Resolves the Effective Permission for one asset write; this call site
/// additionally applies workspace Grant Ceilings before the min().
```

## Retired Terms

These MUST NOT appear in code, docstrings, or new steering — except explicitly negated, or
in historical rationale docs — because they name rejected designs and will mislead both
readers and models:

- **lockfile / `.combobulate.lock` / digest inventory / applied-state tracking** — the
  rejected persistence model. The replacement concept is Ensure Assessment / Stateless
  Assessment. (The advisory file lock for a future sync daemon is unrelated process mutual
  exclusion — call it a "process lock", never "lockfile".)

- **features** — replaced by Tags (harness Format Generations declare `capabilities`, not
  features).

- **flags** (bootstrap selection sense) — replaced by Tags across all steering. CLI flags
  in the ordinary command-line-argument sense are fine.

## What This Prevents

- **Dead paraphrases** — docstrings that re-describe a contract vaguely instead of
  activating it by name.

- **Synonym drift** — the same concept accumulating names ("drift scan", "config audit",
  "sync check") until code and steering disagree.

- **Resurrected designs** — retired terms quietly reintroducing rejected architecture
  (a "lockfile" mention invites someone to build one).

- **Bare coined labels** — project terms used without an in-repo body, violating the Iron
  Rule.
