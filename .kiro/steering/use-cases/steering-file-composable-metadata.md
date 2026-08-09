---
inclusion: fileMatch
fileMatchPattern: ".kiro/specs/**"
---
# Use Case: Steering File Distribution with Composable Metadata

## Scenario

An upstream distributes steering files (markdown documents that guide agent behavior) to
consuming projects. Each steering file carries metadata that controls:

- What files it applies to (file matching patterns)
- How it gets included (always, conditionally, manually)
- What other steering files or features it depends on
- How consumers can override its targeting without forking the source

## Metadata Model

Each steering file has associated metadata (front-matter or sidecar) declaring:

```yaml
inclusion: fileMatch
fileMatchPattern: "**/*.py"
depends:
  - python-base
  - type-checking
```

This says: "include this steering file when the project has Python files matching the pattern,
and only when the `python-base` and `type-checking` features are also adopted."

## Composable File Matching

A single upstream steering file might declare a broad pattern like `**/*.py`. But a consuming
project may need to split that into multiple narrower scopes:

- `src/backend/**/*.py` for backend-specific steering
- `src/frontend/**/*.py` for frontend-specific steering (different rules)
- `tests/**/*.py` for test-specific steering

The consumer configuration can override the upstream's `fileMatchPattern` per-file or
per-directory, breaking one broad pattern into multiple targeted applications of the same
steering content. The override cascade resolves as:

1. Consumer file-level override (most specific)
2. Consumer directory-level override (longest path prefix)
3. Upstream source metadata (fallback)

## Propagation Toward Dependencies

When a steering file declares dependencies, the metadata propagation ensures:

- If a dependency's file match pattern is narrower than the dependent's, the dependent
  inherits the narrower scope (it cannot apply where its dependency does not).
- If a consumer overrides the pattern on a dependency, dependents see the override.
- Conflicts between dependency patterns and consumer overrides are reported rather than
  silently resolved.

## Multiple Inclusion Routes

A steering file can be included via multiple routes simultaneously:

- Directly by the consumer config (explicit selection)
- As a dependency of another selected steering file
- Via a platform preset that includes it by default

The effective inclusion is the union of all routes. Exclusion at any level removes it from
all routes (exclusion wins over inclusion).

## Key Properties

- Steering files carry metadata about targeting, inclusion, and dependencies
- Consumers override targeting without forking upstream sources
- Broad upstream patterns can be split into narrower consumer-specific scopes
- Dependencies propagate file matching constraints downward
- Multiple inclusion routes coexist; exclusion is authoritative
- The override cascade is deterministic and per-key (not all-or-nothing)
