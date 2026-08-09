---
inclusion: manual
---
# Use Case (Draft): Cooldown-Gated Sync, Advisories, and Blocking Gates

## Problem

Two opposing forces on sync frequency:

1. Upstreams publish often; consumers don't want churn on every commit. Per-upstream
   **cooldowns** rate-limit synchronization.
2. Some updates cannot wait — a CVE-driven policy change, a guardrail fix for an agent
   misbehavior. These must **bypass cooldowns**, and for the highest severity, **block
   agent/harness activity until applied**: "this needs to be applied now — hold agent work
   in Kiro (or any harness) until sync has run."

The bridge between them is a structured **advisory channel** with severity levels bounded by
the trust model, and a fast **gate** command that harness hooks, pre-commit, and CI can call.

## Cooldown Configuration

```toml
[[upstreams]]
name = "org-security"
source = "git+https://github.com/org/security-baseline.git"

[upstreams.cooldown]
interval = "7d"            # Minimum time between staleness fetches / syncs
bypass_on_urgent = true    # urgent+ advisories ignore the cooldown

[upstreams.gates]
allow_blocking = true      # This upstream may emit gate-blocking advisories
                           # (only meaningful with an `enforce` grant — see trust bounds)
fail_mode = "open"         # "open" (default) | "closed" — gate behavior when advisory
                           # freshness cannot be established (network down)
```

Decisions on previously open questions:

- **Cooldowns are per-upstream**, not per-scope. Per-scope frequency splits the same fetch
  into fictional halves; if two cadences are truly needed, register the upstream twice with
  different tag selections.
- **`sync --force` bypasses the cooldown only.** It never bypasses validation, conflict
  resolution, confirmation for executable assets, or permission checks. Force is about
  *when*, never about *what*.
- **Timing state lives in `state.json`** (gitignored, per-developer): `last_fetch`,
  `cooldown_expires`, plus a cache of upstream declarations and advisories. Nothing records
  what was applied — whether an update "has landed" is always assessed by ensure against
  the working tree, never looked up. Fresh clone = no timing state = next command fetches
  and reaches the same conclusions.

## Advisory Channel

Urgency is signaled by a committed file in the upstream repo — not git tags, not commit
message conventions. A file is reviewable in the upstream's own PR flow, diffable, covered
fetched over the same hardened transport as assets, and cheap to fetch.

```toml
# upstream repo: .combobulate/advisories.toml

[[advisories]]
id = "2026-08-cve-shell-hook"
severity = "blocking"            # info | recommended | urgent | blocking
issued = "2026-08-07"
expires = "2026-09-07"           # After expiry, degrades to `recommended`
affects_tags = ["security"]      # Only consumers selecting these tags are affected
summary = "Hook 'security-gate' allows unquoted paths; apply the updated hook immediately."
```

Semantics:

- **An advisory is satisfied by state, not by history.** It is active for a consumer while
  the ensure assessment fails for any asset matching `affects_tags` — i.e., while the tree
  does not yet satisfy the upstream's current declarations for those tags. Once ensure
  passes for the affected scope, the advisory is inert. No record of "who has applied
  what" exists or is needed; a consumer who arrived at the fixed state by any path is
  clean.
- `affects_tags` scopes the blast radius — an advisory about python tooling never gates a
  Rust-only root.
- `expires` prevents permanent forgotten blocks; expiry degrades severity rather than
  deleting the signal.

## Severity Ladder and Trust Bounds

An upstream cannot give itself blocking power by writing a TOML field. Effective severity is
capped by what the consumer granted:

```
effective_severity = min(declared_severity, cap(grant), consumer_gate_config)
```

| Declared | Grant on affected scope | `gates.allow_blocking` | Effective |
| --- | --- | --- | --- |
| info / recommended | any | — | as declared |
| urgent | suggest | — | recommended (reported, no cooldown bypass) |
| urgent | supply / enforce / override | — | urgent (bypasses cooldown, loud in `check`) |
| blocking | anything below enforce | — | urgent at most |
| blocking | enforce / override | false (default) | urgent |
| blocking | enforce / override | true | **blocking** (gate fails) |

Deny rules still win: an advisory whose affected assets are all deny-scoped is inert.
The double opt-in for blocking (`enforce` grant AND `allow_blocking = true`) is deliberate:
handing an upstream the ability to stop your agents is a bigger decision than letting it
enforce file contents, and it must be visible as its own line in the consumer config.

## Staleness Reporting

`combobulate check` reports, per upstream (network permitting, cooldown respected):

- time since last fetch, and the ensure assessment: what is unapplied, what is orphaned
  (divestment candidates, warned early), what is deprecated upstream
- active advisories with declared and effective severity
- whether the cooldown has expired (eligible for routine sync)

`check` never mutates. In CI, `check` reports staleness and fails on drift or effective
`blocking` advisories — it never auto-syncs.

An upstream may request a freshness floor in its `upstream.toml`
(`max_staleness = "30d"`). Like every request, it is bounded by the grant: with `enforce`,
`check` fails when the last successful fetch is older than the floor; below `enforce`,
it's reported as advice.

## The Gate

`combobulate gate [--root <path>] [--fetch --timeout <ms>]`

A scoped ensure assessment, designed to sit inside harness hooks:

1. Read cached upstream declarations and advisories from `state.json`. **No network by
   default.**
2. For each advisory with a potentially-blocking effective severity, run ensure over only
   the advisory-affected assets against the working tree. Satisfied → advisory inert;
   unsatisfied → advisory active.
3. Exit `0` (proceed) or `1` (blocked) with a one-paragraph, human-and-agent-readable
   explanation on stderr: what is blocked, which upstream, and the exact command to resolve
   (`combobulate sync --upstream org-security`).

Properties:

- **Fast:** the scope is a handful of advisory-affected assets, not the full pipeline —
  target tens of milliseconds warm. Suitable for per-prompt or per-tool-use hooks.
- **Stateless verdict:** the gate never consults a record of past syncs — it checks whether
  the tree currently satisfies the affected declarations. Applying the fix by hand, by
  sync, or by cherry-pick all open the gate equally.
- **Freshness:** cached advisories refresh whenever any combobulate command fetches
  (respecting cooldowns; `urgent+` advisories are checked with a lightweight fetch of only
  `advisories.toml` even inside cooldown, when `bypass_on_urgent = true`). `--fetch` forces
  a refresh with a hard timeout budget for CI use.
- **Fail mode:** if advisory freshness cannot be established (never fetched, or stale beyond
  `2 × cooldown`), `fail_mode = "open"` proceeds with a warning; `"closed"` blocks. Open is
  the default — a network outage should not halt development unless the consumer explicitly
  chose that trade for a high-security upstream.

### Harness Wiring (illustrative)

Kiro agent hook — run the gate before agent work starts (exact hook schema varies by Kiro
version; the contract is only "run this command, block on non-zero"):

```json
{
  "name": "combobulate-gate",
  "when": { "type": "agentSpawn" },
  "then": { "type": "runCommand", "command": "combobulate gate", "blockOnFailure": true }
}
```

The same binary contract serves every enforcement point:

- **pre-commit / prek:** `combobulate gate` + `combobulate check` as hooks — drift and
  blocking advisories stop the commit.
- **CI:** `combobulate check --fetch --timeout 10000` — authoritative, network-backed.
- **Other harnesses:** any hook surface that can run a command and honor an exit code.

The hook definitions themselves are distributable assets — an org's upstream can ship the
gate hook (executable asset class rules apply: `supply` minimum, always confirmed).

## Acknowledgment and Snooze

Blocking must not be silently dismissible, but humans need an escape hatch:

```
combobulate advisory ack 2026-08-cve-shell-hook --until 2026-08-12 --reason "waiting on kiro-cli v3 rollout"
```

- Writes a committed record in `resolutions.toml` (audit trail, visible to the whole team).
- An acked `blocking` advisory degrades to `urgent` (loud, cooldown-bypassing, but not
  gating) until `--until`; then it blocks again.
- `info`/`recommended`/`urgent` advisories can be acked indefinitely; `blocking` acks
  require both `--until` and `--reason`.

## Interaction with Conflicts

A cooldown can defer updates that contain conflicts; the conflict then surfaces at the next
eligible sync. An `urgent+` advisory that bypasses the cooldown may therefore surface a
conflict "early" — the hard-stop flow is identical (see Conflict Detection), and a blocking
advisory whose resolution requires a conflict decision keeps the gate closed until the human
resolves it. Urgency accelerates *when* you face the work; it never changes *what* the work
requires.

## Remaining Open Questions

- Should advisory acks in a workspace be per-member or root-level? (Leaning per-member —
  consistent with no-inheritance — with `check --all` summarizing.)
- Should a lightweight advisory endpoint (single-file HTTPS fetch) exist for upstreams whose
  git hosting makes shallow file fetches expensive?
- Gate integration inventory per harness: which hook surfaces exist in Kiro IDE vs. CLI vs.
  Cursor, and which can actually block.

## Relationship to Other Use Cases

- Trust bounds and executable-class hook distribution → Security Model draft
- Ensure classification (unapplied/orphaned/deprecated) → Architecture Overview draft
- Conflicts surfaced by bypass syncs → Use Case: Conflict Detection
- Gate hook distribution → Use Case: Hook Definition Transformation
- Drift + staleness both reported by `check` → Consumer Configuration draft (state files)
