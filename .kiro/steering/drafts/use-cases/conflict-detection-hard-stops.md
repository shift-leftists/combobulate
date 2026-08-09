---
inclusion: manual
---
# Use Case (Draft): Conflict Detection and Hard Stops

## Problem

Two upstreams (or an upstream and local config) disagree on the same key, scope, or file
region. Rather than silently picking a winner, `sync`, `check`, and `validate` must halt,
explain the conflict, and require the human to resolve it explicitly.

## Examples

- Upstream A says `line-length = 120`; upstream B says `line-length = 100` for the same scope.
- Upstream A grants `enforce` on `[linting]`; upstream B grants `override` on the same scope
  with a contradictory value.
- Two upstreams both distribute a `.kiro/steering/python-style.md` with different content.
- An upstream asserts a key that the consumer has explicitly set to a different value in their
  local config.

## Core Challenge

Defining what constitutes a "conflict" vs. a "compatible overlap." Two upstreams both asserting
the same key with the same value isn't a conflict. Two upstreams asserting different values for
the same key is. Two upstreams distributing different files to the same path is. But two
upstreams distributing steering files to different paths that happen to cover overlapping
file-match patterns — is that a conflict?

## Hard Stop Semantics

- When a conflict is detected, the affected command exits non-zero with a structured report.
- The report identifies: which upstreams, which key/path/scope, what each side wants.
- The user must record a resolution in their consumer config before the command will proceed.
- Resolutions persist so the same conflict doesn't re-prompt on every run.

## Questions to Resolve

- What is the resolution format? (Explicit "prefer upstream A for this key"? "Pin this value"?)
- Can resolutions expire? (If upstream A changes its value, does the old resolution still hold?)
- How are resolutions scoped? (Per-key? Per-file? Per-upstream-pair?)
- Does `override` permission level bypass conflict detection? (Can a high-privilege upstream
  win automatically without human intervention?)
- How does `validate` (pre-commit) report conflicts differently from `sync` (interactive)?
- What's the UX for conflicts in CI where there is no human to prompt?

## Relationship to Other Use Cases

- Config assertions can trigger conflicts when two upstreams assert different values
- Permission grants determine whether an upstream can force-resolve a conflict
- Cooldown-gated sync may defer conflict detection until the next sync window
