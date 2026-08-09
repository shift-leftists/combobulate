---
inclusion: manual
---
# Draft: Worked Example Configurations

One coherent scenario exercising every use case. Fictional org **acme** with:

- Two upstreams: `org-platform` (broad platform standards) and `security-team`
  (security baseline, permission policies, may block).
- A monorepo workspace (`acme/mono`) with two members: `services/api` (Python) and
  `services/worker` (Rust), plus a standalone single-root repo (`acme/cli-tool`).

| Use case | Shown in section |
| --- | --- |
| Bootstrap manifest / member bootstrap | §8 |
| Consumer configuration (single root) | §5 |
| Multi-root workspace + catalog + policy | §6 |
| Steering composable metadata + override cascade | §2.1, §5 |
| Redactions (anchored consumer deviations on text assets) | §5 |
| Variants (light/normal/full + harness-focused, context management) | §2.1, §5 |
| Hook definition transformation (YAML → canonical JSON) | §2.2 |
| Agent definition distribution (neutral/native/hybrid, format generations) | §2.3 |
| Config assertion | §2.4 |
| Capability provisioning (MCP) | §2.3, §2.5 |
| External permission propagation + gates (test/advise/block) | §2.6 |
| Cooldown-gated sync, advisories, blocking gate | §1.2, §5, §7 |
| Conflict detection / resolutions | §7 |
| Divestment early warning (deprecation) | §2.1 |
| Trust levels / grants / deny | §1.1, §5, §6 |

---

## 1. Upstream: `org-platform`

```
platform-config/                          # git+https://github.com/acme/platform-config.git
├── .combobulate/
│   ├── upstream.toml
│   ├── advisories.toml
│   └── assets/
│       ├── steering/
│       │   ├── neutral/
│       │   │   ├── python-style.yaml
│       │   │   ├── python-style.yaml.meta.toml
│       │   │   ├── commit-conventions.yaml
│       │   │   └── commit-conventions.yaml.meta.toml
│       │   └── kiro/
│       │       ├── spec-workflow.md
│       │       └── spec-workflow.md.meta.toml
│       ├── hooks/
│       │   ├── neutral/
│       │   │   ├── lint-on-save.yaml
│       │   │   └── lint-on-save.yaml.meta.toml
│       │   └── kiro/
│       │       ├── combobulate-gate.json
│       │       └── combobulate-gate.json.meta.toml
│       ├── agents/
│       │   ├── neutral/
│       │   │   ├── code-reviewer.yaml
│       │   │   └── code-reviewer.yaml.meta.toml
│       │   └── kiro/
│       │       ├── gen2/spec-writer.json
│       │       ├── gen3/spec-writer.md
│       │       └── spec-writer.meta.toml
│       └── assertions/
│           ├── ruff-config.toml
│           └── gitignore-hygiene.toml
└── README.md
```

### 1.1 `upstream.toml`

```toml
[upstream]
name = "org-platform"
description = "Acme platform configuration standards"
version = "2.1.0"

# REQUESTS, not grants. Effective = min(consumer_grant, this).
[upstream.requested_permissions]
linting = "enforce"
formatting = "suggest"
agents = "supply"
hooks = "supply"        # Hooks are executable-class: supply is the useful minimum
mcp = "supply"

[upstream.provides]
tags = ["python", "rust", "linting", "formatting", "style", "git", "workflow",
        "review", "kiro-specific", "all-languages"]

[upstream.conflicts]
incompatible_with = ["legacy-platform-v1"]

[[upstream.tag_rules]]
if_selected = "python"
requires = ["linting"]

[[upstream.tag_rules]]
if_selected = "strict-formatting"
conflicts_with = ["relaxed-formatting"]

# Freshness request — enforced only for consumers granting `enforce` on a scope.
max_staleness = "30d"
```

### 1.2 `advisories.toml`

```toml
[[advisories]]
id = "2026-08-ruff-s-rules"
severity = "recommended"
issued = "2026-08-01"
affects_tags = ["python", "linting"]
summary = "Ruff 'S' (bandit) rules are now part of the linting baseline."
```

## 2. Upstream Assets

### 2.1 Steering with composable metadata (+ deprecation)

`assets/steering/neutral/python-style.yaml` — neutral source, transformed per harness:

```yaml
# Python style steering (comments are for authors; discarded by transform)
name: python-style
inclusion: fileMatch
fileMatchPattern: "**/*.py"        # Broad default; consumers may split (see §5)
depends:
  - python-base
body: |
  # Python Style
  - Follow PEP 8 with a 120-character line limit.
  - Prefer explicit imports; never `from x import *`.
```

`assets/steering/neutral/python-style.yaml.meta.toml`:

```toml
tags = ["python", "linting", "style"]
destination_template = "steering/python-style"   # Harness adapter adds prefix + extension
application = "overwrite"
requires_language = "python"       # Only for consumers declaring [project.languages.python]

# Variants: same logical asset at different context costs (ladder: light < normal < full)
[variants]
default = "normal"

[variants.normal]
source = "python-style.yaml"

[variants.light]
source = "python-style.light.yaml"
description = "Anchor + delta only; examples omitted"

[variants.kiro-lean]
source = "python-style.kiro-lean.yaml"
harnesses = ["kiro-*"]
description = "Kiro-focused condensation; assumes spec contracts are loaded"
```

`assets/steering/kiro/spec-workflow.md.meta.toml` — native asset, exact destination, and a
**deprecation** giving consumers the early divestment warning:

```toml
tags = ["workflow", "kiro-specific"]
destination = ".kiro/steering/spec-workflow.md"
application = "overwrite"
deprecated = true
removal_after = "2026-10-01"       # check reports: "will be divested on/after 2026-10-01"
```

### 2.2 Hook transformation (YAML source → canonical JSON output)

`assets/hooks/neutral/lint-on-save.yaml` — executable-class asset:

```yaml
# Lint Python files on save
version: "1"
hooks:
  - name: "Lint on save"
    trigger: "PostFileSave"
    matcher: "**/*.py"
    action:
      type: "command"
      command: "uv run ruff check --fix {file}"   # Must pass hook lints + any consumer allowlist
```

`assets/hooks/neutral/lint-on-save.yaml.meta.toml`:

```toml
tags = ["python", "linting"]
destination_template = "hooks/lint-on-save"
application = "overwrite"
```

Canonical JSON emitted for a Kiro consumer at `.kiro/hooks/lint-on-save.kiro.hook`
(deterministic key order, injected derived fields, trailing newline):

```json
{
  "id": "lint-on-save",
  "managed_by": "combobulate:org-platform",
  "schema_version": "1",
  "hooks": [
    {
      "action": { "command": "uv run ruff check --fix {file}", "type": "command" },
      "matcher": "**/*.py",
      "name": "Lint on save",
      "trigger": "PostFileSave"
    }
  ]
}
```

`assets/hooks/kiro/combobulate-gate.json` — the gate hook, distributed native
(see §7 for what it does):

```json
{
  "name": "combobulate-gate",
  "when": { "type": "agentSpawn" },
  "then": { "type": "runCommand", "command": "combobulate gate", "blockOnFailure": true }
}
```

### 2.3 Agents: neutral with overrides + MCP requirement; native with generations

`assets/agents/neutral/code-reviewer.yaml`:

```yaml
name: code-reviewer
description: Reviews changes for style and correctness

instructions: |
  You review pull requests for Acme style compliance...

tools:
  categories: [read, search]
  restrictions:
    - capability: read
      effect: deny
      match: [".env*", "credentials*"]

harness_formats:
  kiro: ">=3"
  cursor: ">=1"
  copilot: ">=2"

harness_overrides:
  cursor:
    tools:
      run: { terminal: false }
    actions:
      auto_apply_edits: false

# Capability provisioning: adopting this agent provisions/asserts this MCP server (§2.5)
mcp_servers:
  - name: semgrep
    required: true
    version: ">=1.2"

agents_md:
  section_id: "code-review-guidelines"
  heading: "Code Review Guidelines"

version: "1.0"
```

`assets/agents/kiro/spec-writer.meta.toml` — native, per-generation sources:

```toml
tags = ["workflow", "kiro-specific"]

[native.kiro]
gen3 = { source = "gen3/spec-writer.md", destination = ".kiro/agents/spec-writer.md" }
gen2 = { source = "gen2/spec-writer.json", destination = ".kiro/agents/spec-writer.json" }
```

### 2.4 Config assertions (partial-file, consumer owns the file)

`assets/assertions/ruff-config.toml`:

```toml
tags = ["python", "linting"]
target = "pyproject.toml"
format = "toml"

[[assert]]
key = "tool.ruff.line-length"
value = 120                    # Mismatch = drift by default: fixed by sync at enforce,
                               # reported below; pin in resolutions.toml to keep 100

[[assert]]
key = "tool.ruff.lint.select"
contains = ["S"]               # Scalar list membership, not equality

[[assert]]
when = { file_exists = "setup.cfg" }   # Only evaluated when setup.cfg exists
key = "tool.ruff.extend-exclude"
contains = ["setup.cfg"]
```

`assets/assertions/precommit-baseline.toml` — list-of-dict element identity:

```toml
tags = ["security", "pre-commit", "all-languages"]
target = ".pre-commit-config.yaml"
format = "yaml"
if_file_missing = "create"

[list_keys]                    # Built-ins already cover repos → hooks.id; shown explicit
"repos" = "hooks.id"

[[assert]]
key = "repos"
contains_element = { repo = "https://github.com/psf/black", rev = "24.1.0", hooks = [{ id = "black" }] }
```

`assets/assertions/packaging-state.toml` — file-state assertions:

```toml
tags = ["python", "all-languages"]

[[require_file]]
path = ".editorconfig"
state = "present"
allow_empty = true
create = true

[[require_file]]
path = "setup.py"
state = "absent"               # Never auto-deleted — BOB312 conflict until a human acts
message = "Legacy packaging conflicts with the uv workflow"
```

`assets/assertions/gitignore-hygiene.toml`:

```toml
tags = ["security", "all-languages"]
target = ".gitignore"
format = "lines"

[[assert]]
lines = ["*.env", ".secrets/"]
on_missing = "create"
```

### 2.5 Provisioned MCP entry (output of capability provisioning)

Adopting `code-reviewer` with the `mcp` scope granted at `supply` provisions this into the
consumer's `.kiro/settings/mcp.json` (confirmed — executable-class; full command shown):

```json
{
  "mcpServers": {
    "semgrep": {
      "managed_by": "combobulate:org-platform",
      "command": "uvx",
      "args": ["semgrep-mcp@1.3.2"]
    }
  }
}
```

If the consumer already has `semgrep` at an incompatible version → conflict, hard stop (§7).

---

## 3. Upstream: `security-team`

`security-baseline/.combobulate/upstream.toml`:

```toml
[upstream]
name = "security-team"
description = "Acme security baseline — policies, permission gates, secrets hygiene"
version = "3.0.0"

[upstream.requested_permissions]
security = "enforce"
permissions = "enforce"        # Wants to gate/patch external permission files
hooks = "supply"

[upstream.provides]
tags = ["security", "pre-commit", "all-languages"]

max_staleness = "7d"
```

### 3.1 External permission policy (propagation), tests, and blocks

`assets/permissions/baseline.toml`:

```toml
tags = ["security", "all-languages"]

[[permission_policies]]
repo_match = ["github.com/acme/*"]
repo_exclude = ["github.com/acme/secrets-*"]

[permission_policies.rules]
shell_allow = ["cargo *", "uv *", "npm run *"]
shell_ask = ["git push*", "rm -rf *", "git reset --hard*"]
file_write_deny = [".env*", "credentials*"]

# Test mode: proposed rules must produce these effects or the patch aborts
[[permission_tests]]
description = "Destructive git operations require confirmation"
harness = "kiro"
actions = [
    { command = "git push --force origin main", expected_effect = "ask" },
    { command = "cargo build --workspace", expected_effect = "allow" },
    { file_write = ".env", expected_effect = "deny" },
]

# Block mode: with `enforce` on permissions, check/validate FAILS if violated
[[permission_blocks]]
description = "Force push must never be auto-allowed"
severity = "error"
actions = [
    { command = "git push --force*", must_not_be = "allow" },
]
```

### 3.2 A blocking advisory

`security-baseline/.combobulate/advisories.toml`:

```toml
[[advisories]]
id = "2026-08-cve-shell-hook"
severity = "blocking"          # Effective ONLY where grant=enforce AND gates.allow_blocking
issued = "2026-08-07"
expires = "2026-09-07"
affects_tags = ["security"]
summary = "security-gate hook allows unquoted paths; apply the updated hook immediately."
```

Active while ensure fails for `security`-tagged assets; inert as soon as the tree
satisfies the current declarations — however the fix arrived.

---

## 4. Bootstrap Manifest (HTTP convenience layer)

`https://config.acme.dev/quick-start.json`:

```json
{
  "$schema": "https://combobulate.dev/schemas/bootstrap/v1.json",
  "version": "1",
  "upstream": "git+https://github.com/acme/platform-config.git",
  "ref": "v2.1.0",
  "presets": {
    "python-backend": {
      "description": "Python backend service",
      "tags": ["python", "linting", "review", "all-languages"],
      "grants": { "linting": "enforce", "agents": "supply", "hooks": "supply" }
    },
    "minimal": {
      "description": "Style baseline only",
      "tags": ["style", "all-languages"],
      "grants": { "formatting": "suggest" }
    }
  }
}
```

---

## 5. Single-Root Consumer: `acme/cli-tool`

`.combobulate.toml`:

```toml
version = "1"

[project]
id = "github.com/acme/cli-tool"

[project.languages.python]
version = "3.12"

[harnesses.kiro-ide]
enabled = true
version = "1.2.0"

[harnesses.kiro-cli]
enabled = true
version = "2.8.0"              # Gen 2! spec-writer resolves to the gen2 JSON source (§2.3)

# ─── org-platform ────────────────────────────────────────────
[[upstreams]]
name = "org-platform"
source = "git+https://github.com/acme/platform-config.git"
ref = "v2.1.0"
select = ["python", "linting", "review", "workflow", "all-languages"]
variant = "light"               # Context management: condensed variants by default...

[upstreams.overrides.tags."security"]
variant = "full"                # ...but security steering stays complete

[upstreams.grants]
linting = "enforce"
formatting = "suggest"
agents = "supply"
hooks = "supply"
mcp = "supply"

[[upstreams.deny]]
scope = { path = ".env*" }
reason = "Secret files are never managed by upstreams"

[upstreams.cooldown]
interval = "7d"
bypass_on_urgent = true

# Override cascade for composable steering metadata: split the upstream's broad
# `**/*.py` into narrower scopes without forking the source.
# Resolution: file entry > directory entry (longest path) > source metadata.
[[upstreams.overrides.files]]
asset = "steering/neutral/python-style.yaml"
applications = [
    { fileMatchPattern = "src/cli/**/*.py" },
    { name = "tests", fileMatchPattern = "tests/**/*.py" },
]

[[upstreams.overrides.dirs]]
path = "vendored/"
exclude = true                  # No upstream steering applies under vendored/

# Redaction: deviate from distributed text content without forking the source.
# Anchors to the resolved upstream content exactly once; if the upstream changes
# this text, plan hard-stops (BOB230) until a human re-anchors or removes it.
[[upstreams.overrides.files]]
asset = "steering/kiro/spec-workflow.md"

[[upstreams.overrides.files.redactions]]
match = "This document ships `inclusion: manual`, so it loads only when you reference it."
replace = "This copy ships `inclusion: always` for this repository."
reason = "Spec workflow steering is auto-loaded repo-wide here"

# ─── security-team ───────────────────────────────────────────
[[upstreams]]
name = "security-team"
source = "git+https://github.com/acme/security-baseline.git"
ref = "v3.0.0"
select = ["security", "all-languages"]

[upstreams.grants]
security = "enforce"
permissions = "enforce"         # This upstream may gate AND patch permission files
hooks = "supply"

[upstreams.gates]
allow_blocking = true           # Double opt-in complete: enforce + allow_blocking
fail_mode = "open"

# ─── Behavior ────────────────────────────────────────────────
[sync]
on_conflict = "stop"
auto_accept_new_assets = false  # (Executable-class assets are never auto-accepted anyway)
auto_accept_permissions = false

[security]
hook_command_allow = ["uv run *", "cargo *", "combobulate *"]

[ignore]
advisories = [
    { upstream = "org-platform", id = "2026-08-ruff-s-rules" },
]
assets = [
    { upstream = "org-platform", path = "steering/neutral/commit-conventions.yaml" },
]
```

---

## 6. Workspace Consumer: `acme/mono`

Root `.combobulate.toml`:

```toml
version = "1"

[workspace]
members = ["services/*"]
exclude = ["services/legacy-*"]

[workspace.policy]
allow_member_upstreams = false      # The catalog IS the supply-chain surface
required = ["security-team"]        # check --all fails members missing this opt-in

# ─── Catalog (inert until a member opts in) ──────────────────
[workspace.catalog.upstreams.org-platform]
source = "git+https://github.com/acme/platform-config.git"
ref = "v2.1.0"

[workspace.catalog.upstreams.org-platform.grants]   # CEILINGS — members narrow only
linting = "enforce"
formatting = "suggest"
agents = "supply"
hooks = "supply"
mcp = "supply"

[workspace.catalog.upstreams.security-team]
source = "git+https://github.com/acme/security-baseline.git"
ref = "v3.0.0"

[workspace.catalog.upstreams.security-team.grants]
security = "enforce"
permissions = "enforce"

[workspace.catalog.upstreams.security-team.gates]
allow_blocking = true
```

Member `services/api/.combobulate.toml` (Python service — takes ceiling defaults):

```toml
version = "1"

[project]
id = "github.com/acme/mono/services/api"

[project.languages.python]
version = "3.12"

[harnesses.kiro-ide]
enabled = true
version = "1.2.0"

[[upstreams]]
catalog = "org-platform"
select = ["python", "linting", "review", "all-languages"]

[[upstreams]]
catalog = "security-team"          # Required by workspace policy
select = ["security", "all-languages"]
```

Member `services/worker/.combobulate.toml` (Rust service — pins narrowed grants):

```toml
version = "1"

[project]
id = "github.com/acme/mono/services/worker"

[project.languages.rust]
edition = "2024"

[harnesses.kiro-cli]
enabled = true
version = "3.1.0"

[[upstreams]]
catalog = "org-platform"
select = ["rust", "linting", "all-languages"]

[upstreams.grants]                 # Narrower than ceilings: immune to ceiling raises
linting = "enforce"
agents = "read"                    # Catalog allows supply; this team wants catalog-only
mcp = "read"

[[upstreams]]
catalog = "security-team"
select = ["security", "all-languages"]
```

---

## 7. Decisions of Record: `resolutions.toml`

`services/api/.combobulate/resolutions.toml`:

```toml
# Conflict: two upstreams assert different values for the same key
[[resolutions]]
created = "2026-08-09"
description = "Prefer org-platform's line-length over security-team's"
key = "tool.ruff.line-length"
prefer_upstream = "org-platform"
reason = "Team consensus: 120 chars is our standard"
expires_on_change = true           # Re-prompts if either upstream changes its value

# Pin: this value is deliberately ours — sync never overwrites it (BOB702, not BOB304)
[[pins]]
key = "tool.ruff.lint.select"
value = ["E", "F"]
reason = "S rules staged for next quarter"

# Acknowledged blocking advisory (temporary, audited; degrades blocking → urgent)
[[acks]]
advisory = "security-team/2026-08-cve-shell-hook"
until = "2026-08-12"
reason = "Waiting on kiro-cli v3 rollout in CI images"
by = "spencersr"
```

Gate wiring beyond the Kiro hook (§2.2) — `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: local
    hooks:
      - id: combobulate-gate
        name: combobulate gate (blocking advisories)
        entry: combobulate gate
        language: system
        pass_filenames: false
        always_run: true
      - id: combobulate-check
        name: combobulate ensure assessment
        entry: combobulate check
        language: system
        pass_filenames: false
        always_run: true
```

CI (authoritative, network-backed):

```yaml
- name: Configuration compliance
  run: |
    combobulate check --all --fetch --timeout 10000
    combobulate validate
```

---

## 8. CLI Walkthroughs

```bash
# Single root: bootstrap from manifest preset
combobulate bootstrap https://config.acme.dev/quick-start.json --preset python-backend

# Single root: direct git bootstrap, non-interactive
combobulate bootstrap git+https://github.com/acme/platform-config.git \
    --select "python,linting,review,all-languages"

# Workspace member: bootstrap against the catalog (no URL, ceilings enforced)
cd services/api
combobulate bootstrap --catalog org-platform --select "python,linting,review"
combobulate bootstrap                 # No args in a workspace: list catalog entries,
                                      # flag unmet `policy.required` opt-ins

# Day 2
combobulate check                     # Ensure assessment: unapplied / orphaned / deprecated
combobulate sync                      # Apply plan (cooldowns respected; confirmations)
combobulate sync --force              # Bypass cooldown ONLY — never confirmations/conflicts
combobulate gate                      # Harness-hook entry point: blocked or proceed
combobulate advisory ack 2026-08-cve-shell-hook --until 2026-08-12 --reason "..."

# Divestment: deselect a tag, see the warning, then remove cleanly
combobulate tags remove org-platform workflow
combobulate check                     # "orphaned: .kiro/steering/spec-workflow.md
                                      #  (will be divested — no longer selected)"
combobulate divest --upstream org-platform --tag workflow

# Workspace
combobulate check --all
combobulate workspace verify          # Members vs. policy: required opt-ins, ceilings
```

## Notes

- All syntax here is illustrative and non-normative; where an existing draft defines a
  schema, that draft wins. Sections marked with § cross-reference within this file only.
- Grant ladder used throughout: `read < suggest < supply < enforce < override`.
- No lockfile, no digest inventory anywhere: every assessment shown is recomputed from
  config + upstream declarations against the working tree (ensure semantics).

## Relationship to Other Drafts

- Schemas exercised → Consumer Configuration, Bootstrap Manifest, Upstream Asset Layout
- Advisory/gate examples → Use Case: Cooldown-Gated Sync
- Permission policy/tests/blocks → Use Cases: External Permission Propagation, External
  Permission Gates
- Agent and generation examples → Use Case: Agent Definition Distribution
- Assertion examples → Use Case: Config Assertion
- Hook YAML→JSON example → Use Case: Hook Definition Transformation
- Steering metadata + override cascade → Use Case: Steering File Composable Metadata
- Executable-class handling shown in §2.2/§2.5 → Security Model draft
