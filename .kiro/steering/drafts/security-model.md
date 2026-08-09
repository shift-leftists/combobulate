---
inclusion: manual
---
# Draft: Security Model — Threat Analysis and RCE Reduction

## Purpose

Combobulate distributes configuration that shapes what automated agents are allowed to do.
That makes it a high-value supply-chain target: a compromised upstream doesn't just change a
lint rule, it can potentially instruct an agent to run commands. This document is the
consolidated threat model and the hardening requirements every other draft inherits.

The organizing principle: **combobulate must never be the component that turns "attacker can
commit to a config repo" into "attacker can run code on a developer machine."** Every design
decision is evaluated against that escalation.

## Trust Chain (Recap)

```
Human decision (bootstrap / PR review of .combobulate.toml)
  → Consumer config: upstream registered with scoped grants + tag selection
    → Effective permission = min(consumer_grant, upstream_request); deny is absolute
      → Plan computed read-only from config + upstream declarations + working tree
        → Apply writes only from the frozen plan (never re-reads sources)
          → Assets land in-repo (reviewable) or in external permission files
            (only with explicit `permissions` scope grant + confirmation)
```

Every link is explicit, committed, and auditable. No link may be established implicitly
(autodetection, inheritance, or environment probing).

## Threat Model

### Adversaries

| Adversary | Capability | Primary goal |
| --- | --- | --- |
| Compromised upstream | Can commit arbitrary content to a trusted config repo | RCE on consumer machines; weaken agent guardrails |
| Malicious manifest host | Controls the bootstrap manifest URL | Point consumers at attacker upstream; escalate grants |
| Network attacker | MITM between consumer and upstream | Substitute assets in transit |
| Malicious PR author | Can propose changes to the consumer repo | Escalate grants, add upstreams, disable safety in `.combobulate.toml` |
| Prompt injector | Can influence synced steering/agent content | Steer the consuming agent into unsafe tool use |

### What Combobulate Protects

1. **Execution integrity** — nothing fetched is ever executed by combobulate itself.
2. **Write integrity** — only declared destinations inside the workspace root (or explicitly
   granted external permission files) are ever written.
3. **Trust integrity** — no upstream can expand its own authority; escalation always requires
   a human-reviewed change on the consumer side.
4. **Agent guardrails** — permission files and permission gates are the backstop; combobulate
   must never weaken them without an explicit, scoped, confirmed grant.

## RCE Vector Analysis (Ranked)

Not all assets are equal. The pipeline dispatches on content kind; the security model
dispatches on **execution proximity** — how directly the asset can cause code execution.

### Tier 1: Directly executable — hook definitions

Hook definitions cause harnesses to run commands on events (save, commit, agent lifecycle).
A distributed hook IS remote code execution by design; the question is only who authorized it.

Requirements:
- Hooks belong to the **executable asset class** (below). Minimum effective permission to
  distribute a hook: `supply`. They are NEVER covered by `auto_accept_new_assets` — first
  sync of any new or changed hook always shows the full resolved command line and requires
  confirmation, regardless of sync settings.
- Static lints run on every hook at plan time, and failures are hard stops at `supply` level
  (an upstream with `override` can only downgrade them to prominent warnings, never silence):
  - network-to-shell patterns (`curl … | sh`, `wget … | bash`, `iex (irm …)`)
  - interpreter with inline remote code (`python -c "$(…)"`, `node -e` fetching URLs)
  - commands resolving outside the workspace root or PATH-shadowing via relative paths
  - environment exfiltration patterns (`env`, `printenv`, `set` piped to network tools)
- The consumer may declare a hook command allowlist
  (`[security] hook_command_allow = ["cargo *", "uv run *", "npm run *"]`). When present,
  any hook whose command doesn't match is a hard stop — from any upstream, at any grant.

### Tier 2: Execution by configuration — MCP server configs

An MCP server entry is a `command` + `args` the harness will spawn. Provisioning one is
arranging future code execution.

Requirements:
- MCP server configs are executable-class assets: minimum `supply`, never auto-accepted,
  full command line displayed at confirmation.
- Commands must resolve to a bare program name (PATH lookup) or a path inside the workspace
  root. Absolute paths outside the workspace and home-relative paths are hard stops.
- Inline secrets in `env` blocks are rejected at validation (credentials are environment-
  sourced at runtime, never distributed — consistent with "no secrets in state").
- Version/args changes to an already-adopted server re-trigger confirmation (a changed
  `args` array is a new execution grant, not a routine update).

### Tier 3: Execution by persuasion — steering files, agent definitions, skills

These don't execute anything, but they are injected into agent context and can instruct an
agent to use its tools destructively. Treat them as a prompt-injection surface.

Requirements:
- Content is opaque to combobulate (no NLP scanning pretensions), so the controls are
  provenance and review: management markers identify origin, sync shows diffs, first-time
  assets require confirmation by default, and drift detection catches out-of-band edits.
- Agent definitions that request shell/write tool categories or weaken inline permission
  rules relative to the currently-applied version are flagged in the plan output as
  **capability expansions**, listed separately from content changes.
- The external permission file remains the backstop: a prompt-injected agent still hits the
  harness permission gate. This is why permission propagation (Tier 4) has the strictest
  scope in the entire system.

### Tier 4: Guardrail modification — external permission propagation

Writing to harness permission files outside the repo is the highest-consequence operation:
it changes what every agent in that workspace may do silently.

Requirements (in addition to the External Permission Propagation use case):
- Requires the dedicated `permissions` scope grant; no other grant implies it.
- Rules that widen permissions (anything → `allow`) are always shown individually at
  confirmation; rules that narrow (allow → ask/deny) may batch.
- Permission tests (External Permission Gates use case) run against the proposed file
  before writing; a failed expectation aborts the patch.
- Every propagation appends to an audit log (`.combobulate/audit.log`, committed) recording
  upstream, grant, rule delta, and timestamp.

### Tier 5: The tool itself — transport, parsing, writing

Combobulate's own attack surface. Covered by the invariants below.

## The Executable Asset Class

Asset types whose adoption arranges code execution: **hooks, MCP server configs, and agent
definitions that embed permission rules or MCP servers**. The class is a property declared
per asset type in the pipeline (alongside content kind), so new asset types must opt in
explicitly — an asset type is never executable by default.

Class rules (enforced by the pipeline, not by convention):

1. Minimum effective permission `supply` (i.e., `read`/`suggest` upstreams can only catalog
   and recommend them).
2. Exempt from every auto-accept setting. Confirmation shows the fully resolved artifact
   (post-transform), not the neutral source.
3. Changes re-confirm. A resolved artifact that differs from what the human last confirmed
   is presented again; nothing about executable assets is ever silently updated.
4. Static lints run at plan time; lint failures are collected and reported like validation
   failures (atomic failure — zero writes).
5. Divestment of an executable asset is always eager: `divest` removes it in the same run,
   never deferred behind a cooldown.

## No-Execution Invariants

These hold across bootstrap, sync, check, validate, and divest:

- **Parse, never evaluate.** Fetched content is parsed with known formats (TOML, JSON, YAML,
  Markdown). No format with executable semantics is ever evaluated (no YAML custom tags, no
  template engines, no embedded expression languages). Transforms are pure functions from
  parsed input to serialized output.
- **Git without git's execution surface.** Clones run with `core.hooksPath=/dev/null`,
  `core.fsmonitor=false`, no submodule init, shallow, single-branch. Better: use a pure-Rust
  git implementation (gitoxide) so no git binary and no git config on the host machine is
  consulted at all — host-level `core.pager`, `credential.helper`, and alias configs are
  attack surface combobulate shouldn't inherit.
- **No install steps.** Capability provisioning writes configuration entries; it never runs
  installers. Missing system prerequisites are reported, not fetched.
- **No environment probing for trust decisions.** Languages, harnesses, and workspace roots
  are declared, never autodetected (file creation must not be a privilege escalation vector).

## Transport and Parser Hardening

- TLS mandatory for HTTPS manifests and git remotes; certificate validation never disabled;
  no redirect across origins for manifests.
- Response limits: manifest ≤ 1 MiB; individual asset ≤ 4 MiB; upstream clone ≤ 256 MiB
  (all configurable downward, not upward, by the consumer).
- Parser limits: nesting depth ≤ 64; YAML anchors/aliases disabled (billion-laughs); strings
  strictly UTF-8; duplicate keys are errors, not last-wins.
- Symlinks inside the upstream clone are never followed when reading assets; a symlinked
  asset is a validation error.

## Write-Path Hardening

- Destination paths: relative, no `..`, resolved inside the workspace root after
  normalization. Blocklist: `.git/`, `.combobulate/state.json`, and any consumer
  deny-scoped path.
- Writes refuse to traverse symlinks (open parent directories with `O_NOFOLLOW` semantics;
  on platforms without it, lstat-verify each component). A destination whose existing parent
  is a symlink is a hard stop.
- Case-collision detection: two planned outputs differing only by case are a validation
  error (protects case-insensitive filesystems from silent clobbering).
- All writes are temp-file + atomic rename within the destination directory; interrupted
  apply leaves either the old or the new file, never a partial.
- Files lacking the `combobulate:managed` marker are never overwritten below `override`
  grant (clobber protection for human-authored files).

## Integrity: Stateless Assessment

Combobulate keeps **no record of what was applied**. Assets are frequently patched into
files the consumer owns (assertions, managed sections, permission rules) — tracking what has
and hasn't been patched or overwritten is not reliably possible, so nothing is built on it.
Instead, every assessment is recomputed from three inputs and nothing else:

```
expected = f(consumer config, upstream declarations)
assessment = ensure(expected, working tree)
```

Security consequences of the stateless model:

1. **Nothing to poison.** There is no applied-state database an attacker can desynchronize
   from reality. If the tree satisfies the declarations, `check` passes; if it doesn't, it
   fails — regardless of any claimed history.
2. **Tamper evidence via recomputation.** A PR that edits managed content (whole files or
   marked sections) diverges from the recomputed expected state and fails `check` in CI.
   Assertions are re-evaluated live against the actual files, so weakening an asserted key
   is caught even inside a consumer-owned file.
3. **Divestment is an assessment, not a ledger.** Managed content is discovered by its
   in-file provenance (`combobulate:managed` markers, managed section markers) — never by a
   stored inventory. Content bearing a marker that the current resolution no longer produces
   is an **orphan**: reported by `check` as a divestment candidate (with early warning)
   before `divest` removes it. A fresh clone reaches identical conclusions.
4. **Plan/apply integrity is architectural.** The plan holds the fully resolved content to
   write; apply writes from the frozen plan and never re-reads sources — there is no window
   between review and write for content substitution.

Ref pinning guidance by grant level: upstreams granted `enforce` or `override` on any scope,
or any `permissions` grant, SHOULD be ref-pinned (`ref = "vX.Y.Z"`) so their declarations
change only on an explicit, reviewed ref bump.

## Provenance

Provenance leans on the platform, not on combobulate-invented machinery: TLS transport, the
upstream host's access controls, and ref pinning. For upstreams crossing an organizational
trust boundary, pin refs to signed tags and verify them out-of-band through the host's
existing signing story; combobulate does not maintain its own signature scheme.

## Consumer Config as a Sensitive File

`.combobulate.toml` changes are as sensitive as CI pipeline changes. Recommended controls
(combobulate can distribute these as assets, pleasingly recursively):

- CODEOWNERS entry routing changes to a platform/security group.
- A distributed pre-commit/CI hook that renders a human-readable trust delta for any change:
  "grant on `security` raised suggest → enforce for upstream org-baseline" — reviewers see
  the semantic change, not a TOML diff.
- Upstream permission requests exceeding the granted level are inert (`min()` semantics)
  and reported by `check` as "upstream requests more than granted" — escalation on the
  upstream side has no effect until a human raises the grant in a reviewed config change.

## Multi-Root Workspaces

Security posture for workspace mode (full design in Consumer Configuration draft):

- No implicit inheritance. A member root's trust is legible from at most two files: its own
  `.combobulate.toml` (which names what it opted into) and the workspace catalog entry it
  references.
- Catalog grants are **ceilings**: members may narrow, never widen. Widening requires
  editing the root config — one reviewed file, bounded blast radius.
- Workspace policy can forbid ad-hoc member upstreams (`allow_member_upstreams = false`),
  collapsing the org's supply-chain surface to the catalog.

## Residual Risks (Accepted, Documented)

- A trusted upstream can distribute a *semantically* harmful steering file that passes every
  structural check. Mitigation is process (review, provenance, markers), not tooling.
- A consumer who grants `override` + `permissions` to an upstream has delegated their
  guardrails. Combobulate makes that delegation loud, scoped, and revocable — it cannot make
  it safe.
- Gate fail-open (default) means a network outage can delay a blocking advisory. Fail-closed
  is available per-upstream for environments that prefer availability loss over staleness.

## Relationship to Other Drafts

- Ensure/divestment assessment semantics → usage steering (`check`) and Architecture
  Overview draft
- Executable asset confirmation UX → Use Case: Hook Definition Transformation,
  Use Case: Capability Provisioning
- Permission file writing rules → Use Case: External Permission Propagation;
  pre-write simulation → Use Case: External Permission Gates
- Advisory/blocking trust bounds → Use Case: Cooldown-Gated Sync
- Escalation re-approval → Conflict Detection (permission request changes are hard stops)
- Layered ownership picture → Architecture Overview draft
