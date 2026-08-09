---
inclusion: manual
---
# Use Case (Draft): External Permission Propagation for IDE/Harness Safety Controls

## Problem

Tools and harnesses maintain permission files outside the repository — in user-level or
workspace-root-indexed locations — for safety reasons. These permissions control what
automated actions (shell commands, file writes, tool invocations) the agent is allowed to
perform without human confirmation. Because these files live outside the repo, they cannot
be distributed via normal in-repo config sync. But teams need to propagate permission
policies to developers' machines: relaxing restrictions for trusted internal projects,
tightening them for sensitive repos, or establishing baseline safety rules.

## Real-World Example

Kiro stores per-workspace permissions at:

```
~/.kiro/workspace-roots/<workspace-hash>/permissions.yaml
```

A typical file:

```yaml
rules:
  - capability: all
    effect: allow
  - capability: shell
    effect: ask
    match:
      - "rm *"
      - "rm -rf *"
      - "rmdir *"
      - "git push*"
      - "git reset*"
      - "git clean*"
```

This file cannot live in the repository (it's a security boundary — the repo shouldn't be
able to silently grant itself permissions). But for internal projects where the team has
decided "this repo's agent can auto-run tests, auto-format, auto-commit to branches," that
permission policy needs to propagate to every developer who clones the repo.

## Core Challenge

The fundamental tension: **the repo wants to declare what permissions it needs, but the
permission system exists specifically to prevent the repo from granting itself power.** The
resolution requires an out-of-band trust establishment — the human (or organization) must
have pre-authorized the upstream to propagate permission policies.

## Propagation Model

1. **Upstream declares a permission policy** — what capabilities it wants allowed/asked/denied
   for consuming projects.
2. **Consumer's combobulate config grants the upstream `supply` or `override` on the
   `permissions` scope** — this is the trust establishment.
3. **During `sync`, combobulate resolves the permission policy and determines the target
   location** — it must discover where the harness stores its permission file (harness-specific
   path resolution).
4. **Combobulate patches or overwrites the external permission file** — respecting the granted
   permission level (supply = add rules that don't exist; override = replace conflicting rules).
5. **`check` verifies the external file matches the expected state** — drift detection works
   against the external file, not just in-repo files.

## Harness-Specific Path Resolution

Each harness stores permissions differently:

- **Kiro**: `~/.kiro/workspace-roots/<hash>/permissions.yaml` (hash derived from workspace path)
- **Cursor**: potentially in `~/.cursor/` or similar
- **Generic**: harness declares its permission file location via a combobulate adapter

Combobulate needs a harness adapter that can:
- Compute the external file path for a given workspace
- Read the current permission state
- Write/patch the permission file in the harness's expected format

## Scope Matching

Permissions may apply conditionally based on repository identity:

```toml
[[upstreams.permission_policies]]
# Only apply to repos matching these patterns
repo_match = [
    "github.com/our-org/*",
    "github.com/our-org-internal/*",
]

# Don't apply to these even if they match above
repo_exclude = [
    "github.com/our-org/secrets-*",
]

[upstreams.permission_policies.rules]
# What the upstream wants to propagate
shell_allow = ["cargo *", "npm *", "uv *"]
shell_ask = ["git push*", "rm -rf *"]
file_write_allow = ["src/**", "tests/**"]
file_write_deny = [".env*", "credentials*"]
```

This allows an org-level upstream to say "for all our repos, agents can run build tools
freely, but must ask before pushing or deleting" — while excluding sensitive repos entirely.

## Safety Invariants

- **A repository cannot escalate its own permissions.** The trust chain must go:
  human → combobulate consumer config → upstream grant → permission policy. At no point
  does the repository itself get to decide.
- **Deny always wins.** If the consumer's local permission file has an explicit deny, no
  upstream can override it unless the consumer has granted `override` on that specific rule.
- **First-time propagation requires explicit opt-in.** The first time a permission policy
  would be written to an external file, `sync` must stop and show what it wants to write.
  Subsequent updates can be automatic if the consumer configured auto-accept.
- **Audit trail.** Every permission propagation is logged with: what changed, which upstream
  requested it, when, and what grant authorized it.

## Questions to Resolve

- How does combobulate discover the harness and its permission file path? (Config? Auto-detect
  based on what's installed? Require explicit harness declaration?)
- What's the merge strategy for permission rules? (Append new rules? Replace by capability?
  Full overwrite?)
- How does this interact with multiple upstreams that both want to set permission policies?
  (Union? Conflict? Priority order?)
- Can a permission policy be scoped to specific branches or environments? (e.g., "allow
  auto-push on feature branches only")
- How does revocation work? If a developer removes an upstream, do its propagated permissions
  get rolled back?
- What format normalization is needed? (The upstream authors in a neutral format; the output
  must match what the harness expects — YAML for Kiro, JSON for others, etc.)
- How does this work in ephemeral environments (CI, Codespaces, devcontainers) where the
  harness config path may be different?
- Should there be a "dry-run" mode that shows what permissions would be propagated without
  writing anything?

## Relationship to Other Use Cases

- Permission propagation requires trust establishment → existing permission grant model
- Conflicts between two upstreams' permission policies → Use Case: Conflict Detection
- Harness-specific output transformation → Use Case: Agent Definition Distribution
- External file patching is a specialized form of → Use Case: Config Assertion
  (but outside the repo boundary)
- MCP server permissions may be a subset of this → Use Case: Capability Provisioning
