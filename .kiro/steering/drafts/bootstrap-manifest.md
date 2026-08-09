---
inclusion: manual
---

# Draft: Bootstrap Manifest Format

## Purpose

The bootstrap manifest is a thin entry point for initializing a project's combobulate
configuration. It is NOT the source of truth for what assets exist or how they relate —
that lives in the upstream repository's self-description (`upstream.toml` and asset metadata).
The manifest is a pointer with sensible defaults: "here's an upstream, here are recommended
tags and grants for common project shapes."

Bootstrap is the first sync. The manifest helps the user make their initial selections, then
gets out of the way. It is not a runtime dependency — once `.combobulate.toml` is generated,
the manifest is never consulted again.

## Delivery Mechanisms

### 1. HTTP(S) URL (preset manifest)

```
combobulate bootstrap https://config.example.com/quick-start.json --preset python-backend
```

- The URL returns a JSON document: a set of presets pointing at an upstream.
- TLS is mandatory — HTTP is rejected.
- `Content-Type: application/json` required.
- The manifest is not persisted. It's consumed once to generate `.combobulate.toml`.

### 2. Git repository reference (direct discovery)

```
combobulate bootstrap git+https://github.com/org/platform-config.git
```

- Combobulate clones (shallow, single-branch) the referenced repository.
- Reads `.combobulate/upstream.toml` — the upstream's self-description.
- Presents available tags to the user for selection (interactive or via `--select` flags).
- Resolves tag rules (requirements, conflicts) against the selection.
- Generates `.combobulate.toml` and runs the first sync.
- Temp clone deleted after completion.

This is the primary mechanism. The HTTP manifest exists as a convenience layer over it.

### 3. Combined (HTTP manifest points at git upstream)

The HTTP manifest is just a pointer:

```json
{
  "$schema": "https://combobulate.dev/schemas/bootstrap/v1.json",
  "version": "1",
  "upstream": "git+https://github.com/org/platform-config.git",
  "ref": "v2.1.0",
  "presets": {
    "python-backend": {
      "description": "Python backend service with FastAPI",
      "tags": ["python", "security", "linting", "review", "all-languages"],
      "grants": {
        "linting": "enforce",
        "security": "enforce",
        "agents": "supply",
        "formatting": "suggest"
      }
    },
    "rust-service": {
      "description": "Rust microservice with axum",
      "tags": ["rust", "security", "linting", "review", "all-languages"],
      "grants": {
        "linting": "enforce",
        "security": "enforce",
        "agents": "supply"
      }
    },
    "minimal": {
      "description": "Security baseline only",
      "tags": ["security", "all-languages"],
      "grants": {
        "security": "enforce"
      }
    }
  }
}
```

When a preset is selected, combobulate:

1. Clones the upstream at the specified `ref` (or default branch if omitted).
2. Validates that the upstream's `upstream.toml` provides the tags the preset selects.
3. Resolves tag rules from `upstream.toml` against the preset's tag selection.
4. Generates `.combobulate.toml` with the upstream, tags, and grants from the preset.
5. Runs the first sync.

## Security Model

### Fetching

- TLS mandatory for both HTTP manifests and git clones. No exceptions.
- No authentication headers sent by default. Auth requires explicit credential configuration
  in the user's environment (environment variables per the transport/credentials model).
- Git clone performed with hooks disabled (`core.hooksPath=/dev/null`).
- Submodules not initialized. Symlinks not followed.
- Temp clone directory deleted after bootstrap regardless of success or failure.

### Manifest as Untrusted Input

The HTTP manifest is untrusted. It is validated against the JSON schema and rejected if:

- Schema version is unrecognized.
- `upstream` field is missing or not a valid git+https URL.
- Preset tag lists reference tags that don't exist in the upstream's `upstream.toml`
  (validated after clone).
- Preset grants exceed what the upstream requests in `upstream.toml.requested_permissions`
  (a preset cannot grant more than the upstream asks for — this prevents a compromised
  manifest from escalating permissions beyond what the upstream itself declares).

### Bootstrap Inside a Workspace

When bootstrap runs in a directory matched by a workspace root's `members` globs, it
becomes member bootstrap:

```
combobulate bootstrap --catalog org-platform --select "python,linting"
```

- The upstream definition (source, ref, grant ceilings) comes from the root catalog — no
  URL, no manifest, no re-declared grants. The member config records only the opt-in and
  selection.
- Grants beyond the catalog ceiling are rejected at bootstrap, not discovered later.
- `combobulate bootstrap` with no arguments in a workspace lists catalog entries (and
  flags any `policy.required` entries not yet opted into) — the lowest-friction adoption
  path an org can offer.
- Manifest/URL bootstrap is still allowed for members only when
  `policy.allow_member_upstreams = true`.

### No Code Execution

Bootstrap performs no code execution at any stage:

- No git hooks.
- No build scripts.
- No asset file interpretation beyond parsing known formats (TOML, JSON, YAML, Markdown).
- No template rendering during bootstrap (templates are a sync-time concern if ever added).

### Path Safety

All paths in asset metadata are validated:

- Must be relative (no leading `/`).
- No `..` components.
- No traversal outside the upstream repository root.
- Destination paths validated against a blocklist: cannot target `.git/`, cannot target
  paths outside the consumer's workspace root.

## Resolution During Bootstrap

When using a git upstream directly (no preset manifest), resolution is interactive:

```
$ combobulate bootstrap git+https://github.com/org/platform-config.git

Upstream: org-platform (v2.1.0)
"Organization platform configuration standards"

Available tags:
  Languages:  python, rust
  Concerns:   security, linting, formatting, review, workflow
  Scope:      all-languages, pre-commit, backend

Requested permissions:
  linting:    enforce
  formatting: suggest
  security:   enforce
  agents:     supply
  permissions: suggest

Select tags (comma-separated, or 'all'):
> python, security, linting, review, all-languages

Resolving tag rules...
  ✓ python requires linting — already selected
  ✓ No conflicts detected

Grant requested permissions? [Y/n/customize]:
> Y

Writing .combobulate.toml...
Running first sync...
  ✓ 4 steering files
  ✓ 2 agent definitions
  ✓ 1 hook definition
  ✓ 2 config assertions (will be enforced on next check)

Bootstrap complete. Run 'combobulate check' to verify.
```

Tag rule resolution follows the same algorithm regardless of whether tags come from a preset
or interactive selection:

1. Collect selected tags.
2. Apply `requires` rules: if a selected tag requires another, add it (or fail if that tag
   is explicitly excluded via `--exclude`).
3. Apply `conflicts_with` rules: if two conflicting tags are both selected, fail with a
   clear explanation.
4. The resolved tag set is final.

## What Gets Persisted

After bootstrap, exactly one new committed file is created:

- **`.combobulate.toml`** — the consumer configuration recording the upstream, selected tags,
  and granted permissions.

Plus the first sync's outputs:

- Asset files placed at their declared destinations.
- **`.combobulate/state.json`** — timing state and upstream cache (gitignored).

Nothing records what the first sync applied — from this moment on, `check` recomputes the
expected state from `.combobulate.toml` plus the upstream's declarations and assesses the
tree against it (ensure semantics; see Security Model draft).

The manifest itself is NOT stored. The upstream's `upstream.toml` is NOT copied into the
consumer repo. The consumer's ongoing relationship is with the upstream via `sync`, not
with the manifest.

## Manifest Versioning

- `"version": "1"` — current schema. Thin pointer + presets.
- Schema versions are backwards-compatible within a major version.
- Unrecognized version → clear error: "This manifest requires combobulate >= X.Y."
- The upstream's `upstream.toml` also carries a version field for its own schema evolution,
  independent of the manifest schema.

## Relationship to Other Concepts

- Bootstrap generates → `.combobulate.toml` (see: Consumer Configuration draft)
- The upstream repo's structure is defined by → this doc + `upstream.toml` schema
- Tag rules replace → feature requirements/conflicts from the earlier design
- HTTP manifests are a convenience over → direct git-based bootstrap
- Presets eliminate → the need for users to know available tags upfront
- The bootstrap crate (`combobulate-bootstrap`) implements tag resolution
- The transport crate handles clone/fetch operations
- Security constraints here align with → Use Case: External Permission Propagation
  (bootstrap cannot grant permissions the upstream didn't request)
- Transport hardening, stateless assessment → Security Model draft
- Member bootstrap resolves against → the workspace catalog (Consumer Configuration draft)
