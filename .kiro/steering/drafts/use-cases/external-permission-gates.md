---
inclusion: manual
---
# Use Case (Draft): External Permission Gates — Testing, Advising, and Blocking

## Problem

When distributing or validating external permission configurations, combobulate needs to
understand how each harness actually evaluates its permission rules against real actions.
This understanding enables three distinct modes:

1. **Testing** — before patching a permission file, simulate whether a set of expected actions
   would be allowed/blocked/asked under the proposed rules.
2. **Advising** — without patching anything, report what a project's upstream recommends the
   permissions should be, and highlight gaps between current state and recommendation.
3. **Blocking** — during `check` or `validate`, assert that certain actions MUST be gated
   (asked/denied) and fail if the current permission file would allow them silently.

## The Matching Problem

Each harness has its own matching semantics for permission rules:

### Kiro (current observed behavior)

```yaml
rules:
  - capability: shell
    effect: ask
    match:
      - "rm *"
      - "git push*"
```

- `*` appears to be glob-style (shell wildcard), not regex.
- Matching is against the full command string passed to the shell tool.
- Rules are evaluated top-to-bottom; first match wins (or last match wins? — needs verification).
- Capabilities are coarse categories: `all`, `shell`, `file_write`, `file_read`, etc.

### Other Harnesses (hypothetical)

- **Cursor**: may use regex patterns, may scope by tool name rather than raw command.
- **Copilot**: may not have file-level permission control at all.
- **Generic**: may use a different matching DSL entirely.

Combobulate must model each harness's matching semantics to perform accurate simulation.

## Test Actions

An upstream (or the consumer config) declares test actions — concrete examples of commands or
operations that should produce a known effect under the permission rules:

```toml
[[permission_tests]]
description = "Destructive git operations should require confirmation"
harness = "kiro"
actions = [
    { command = "git push --force origin main", expected_effect = "ask" },
    { command = "git reset --hard HEAD~5", expected_effect = "ask" },
    { command = "git clean -fd", expected_effect = "ask" },
]

[[permission_tests]]
description = "Build tools should run freely"
harness = "kiro"
actions = [
    { command = "cargo build --workspace", expected_effect = "allow" },
    { command = "cargo test", expected_effect = "allow" },
    { command = "npm run build", expected_effect = "allow" },
]

[[permission_tests]]
description = "Secret-adjacent files must never be auto-written"
harness = "kiro"
actions = [
    { file_write = ".env", expected_effect = "deny" },
    { file_write = "credentials.json", expected_effect = "deny" },
]
```

## Three Modes of Operation

### 1. Test Mode (pre-patch validation)

Before propagating a permission policy (Use Case: External Permission Propagation), run
the test actions against the *proposed* rules to verify they produce the expected effects.
If any test fails, the patch is aborted and the failure is reported.

This prevents a bad upstream update from accidentally allowing destructive operations.

```
$ combobulate sync
  ⚠ Permission policy from upstream 'org-baseline' would be patched to:
    ~/.kiro/workspace-roots/abc123/permissions.yaml

  Running permission tests...
    ✓ "git push --force origin main" → ask (expected: ask)
    ✓ "cargo build --workspace" → allow (expected: allow)
    ✗ "rm -rf /" → allow (expected: deny)  ← TEST FAILED

  Aborting permission patch. Test "Destructive operations should be denied" failed.
  The proposed rules would allow "rm -rf /" without confirmation.
```

### 2. Advise Mode (no-patch, gap reporting)

The upstream recommends a permission configuration but the consumer hasn't granted `supply`
or `override` on the permissions scope. Instead of patching, `check` reports the delta:

```
$ combobulate check
  ℹ Upstream 'org-baseline' recommends permission changes:
    Current: "git push*" → allow
    Recommended: "git push*" → ask
    Reason: Org policy requires push confirmation for all repos

  To accept: combobulate sync --accept-permission-advice
  To suppress: add to [ignore] in .combobulate.toml
```

This is purely informational. No files are modified. The consumer decides whether to act.

### 3. Block Mode (assertion during check/validate)

The upstream declares hard requirements — actions that MUST be gated regardless of what the
consumer's current permissions say. If the current external permission file would allow a
blocked action, `check`/`validate` fails:

```toml
[[permission_blocks]]
description = "Force push must never be auto-allowed for this org"
severity = "error"  # or "warning"
actions = [
    { command = "git push --force*", must_not_be = "allow" },
    { command = "git push * --force*", must_not_be = "allow" },
]
```

```
$ combobulate validate
  ✗ BLOCKED: "git push --force*" is currently set to 'allow'
    Upstream 'org-security' requires this action to be 'ask' or 'deny'.
    This is a hard requirement — resolve before committing.

  Exit code: 1
```

## Harness Matching Semantics Modeling

To simulate permission evaluation accurately, combobulate needs a model of each harness's
matching engine:

```rust
trait PermissionMatcher {
    /// Given a set of rules and an action, determine the effect.
    fn evaluate(&self, rules: &[PermissionRule], action: &Action) -> Effect;

    /// Parse a match pattern in this harness's syntax.
    fn parse_pattern(&self, pattern: &str) -> Result<Pattern, PatternError>;

    /// Check if a concrete action string matches a pattern.
    fn matches(&self, pattern: &Pattern, action: &str) -> bool;
}
```

Each harness adapter implements this trait. The Kiro adapter knows that `*` is a glob, that
rules are evaluated in order, and that capabilities scope what rule sets apply.

## Questions to Resolve

- How do we discover the exact matching semantics for each harness? (Reverse-engineer from
  behavior? Harness documentation? Ask harness maintainers for a spec?)
- What happens when a harness updates its matching semantics? (Pattern that used to match
  no longer does — how is this detected?)
- Can test actions be shared across harnesses, or must they be harness-specific? (A `git push`
  command is the same string regardless of harness, but the matching engine differs.)
- How granular are capabilities? (Kiro has `shell`, `file_write` — are there sub-capabilities
  like `shell:destructive` vs `shell:read-only`?)
- Rule evaluation order: first-match-wins? Last-match-wins? Most-specific-wins? This may
  differ per harness.
- Can combobulate itself be a pre-tool-use hook that implements blocking at runtime rather
  than relying on the harness's static permission file? (Active enforcement vs. passive config)
- How does this interact with the permission grant model? What grant level (`suggest` vs
  `enforce` vs `override`) maps to advise vs. block vs. patch?

## Mapping Grant Levels to Modes

| Permission Action | Mode     | Behavior                                        |
|-------------------|----------|-------------------------------------------------|
| `suggest`         | Advise   | Report gaps, no file mutation                   |
| `enforce`         | Block    | Fail `check`/`validate` if rules aren't met    |
| `supply`          | Patch    | Add missing rules (don't remove existing)       |
| `override`        | Patch    | Replace conflicting rules with upstream's value |

## Relationship to Other Use Cases

- Patching the external file is → Use Case: External Permission Propagation
- Conflicts between upstream blocks and consumer preferences → Use Case: Conflict Detection
- The matching engine model is harness-specific like → Use Case: Agent Definition Distribution
- Test actions are a form of assertion similar to → Use Case: Config Assertion
  (but evaluated against matching semantics rather than literal key presence)
