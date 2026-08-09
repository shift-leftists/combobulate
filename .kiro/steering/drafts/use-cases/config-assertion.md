---
inclusion: manual
---
# Use Case (Draft): Config Assertion — Ensuring Required Content and File State

## Problem

An upstream needs to guarantee that a consuming project's existing configuration files contain
specific keys or sections — without owning the entire file. The upstream doesn't distribute a
whole file; it asserts that certain content must be present within a file the consumer owns.
It also needs to assert **file state** itself (a file must exist, must not exist, may be
empty) because file state feeds requirement and conflict handling elsewhere in the system.

## What This Covers

- Partial-content assertions inside files the consumer owns: key/value presence, exact
  values, scalar list membership, dict-list elements matched by identity, and verbatim
  lines — evaluated live on every run and patched minimally.
- File-state assertions: a file must exist (empty allowed), or must not exist — feeding the
  requirement and conflict handling used elsewhere in the system.
- Conditional application: assertions and whole assertion assets gated on file state
  (`when`), so the presence or absence of a file decides whether a configuration path
  applies at all.

## What This Is Not

- **Not a file-content mirror.** Combobulate is a mixin system handling intent — assets are
  selected by tags, placed by harness/IDE adapters, and bounded by grants. An assertion
  asset declares targeted predicates about a specific file; it does not restate the file's
  desired contents wholesale. Whole-file ownership belongs to the distribution pipeline
  (overwrite application mode), not to assertions.
- **Not a ledger.** Nothing records what was previously asserted or patched; every
  evaluation is recomputed against the current file (ensure semantics).
- **Not a deletion mechanism.** Absence violations are reported or hard-stopped, never
  auto-resolved by deleting consumer files.

## Examples

- A security upstream requires `[tool.ruff.lint]` to include `"S"` (bandit rules) in its
  `select` list.
- A compliance upstream requires `.gitignore` to contain `*.env` and `.secrets/`.
- A platform upstream requires the pre-commit config to contain the black hook at a minimum
  rev — an element inside a list of dicts.
- A team upstream requires `.editorconfig` to exist (empty is fine) and `setup.py` to NOT
  exist (legacy packaging conflicts with the uv workflow).
- An upstream's flake8 assertions apply only when `setup.cfg` exists at all.

## Assertion Schema

Assertions live under `assets/assertions/` as TOML (always neutral — no harness concept):

```toml
# assets/assertions/precommit-baseline.toml
tags = ["security", "pre-commit", "all-languages"]
target = ".pre-commit-config.yaml"
format = "yaml"
if_file_missing = "create"       # report (default) | create

# Element identity for lists of dicts (see "List Element Identity" below).
# Built-in knowledge covers well-known files; this table overrides/extends it.
[list_keys]
"repos" = "hooks.id"

[[assert]]
key = "repos"
contains_element = { repo = "https://github.com/psf/black", rev = "24.1.0", hooks = [{ id = "black" }] }
# match_by = "hooks.id"          # optional per-assert override of [list_keys]/built-ins

[[assert]]
key = "fail_fast"
value = true
```

```toml
# assets/assertions/ruff-config.toml
tags = ["python", "linting"]
target = "pyproject.toml"
format = "toml"

[[assert]]
key = "tool.ruff.line-length"
value = 120

[[assert]]
key = "tool.ruff.lint.select"
contains = ["S"]                 # Scalar list membership — order/other members untouched

[[assert]]
key = "tool.mypy"
exists = true                    # Presence-only — any value satisfies

[[assert]]
when = { file_exists = "setup.cfg" }   # Conditional: only evaluated if setup.cfg exists
key = "tool.ruff.extend-exclude"
contains = ["setup.cfg"]
```

```toml
# assets/assertions/gitignore-hygiene.toml — line-oriented files
tags = ["security", "all-languages"]
target = ".gitignore"
format = "lines"
if_file_missing = "create"

[[assert]]
lines = ["*.env", ".secrets/"]   # Each line asserted present verbatim (trimmed compare)
```

### Predicates

Exactly one per `[[assert]]` (zero or several is a validation error):

| Predicate | Meaning |
| --- | --- |
| `value = <v>` | Key exists with exactly this value |
| `contains = [..]` | Key is a list containing these scalar members |
| `contains_element = {..}` | Key is a list of dicts containing an element matched by identity; non-identity fields of a matched element are compared and patched |
| `exists = true` | Key present with any value |
| `lines = [..]` | These lines present verbatim (format = "lines" only) |

### List Element Identity (`list_keys`)

Naive comparison fails on lists of dicts — the dominant real-world case (pre-commit repos,
workflow steps, MCP server arrays). Identity is declared as `"<list expression>" =
"<search key expression>"`:

- List expression: dotted path to a list, wildcards allowed (`jobs.*.steps`).
- Search key: a key of the element dicts (`name`) or parent.child (`hooks.id`), two levels
  max.
- Matching: find the element whose search key equals the expected element's; if found,
  compare remaining asserted fields and patch differences; if not found, append the expected
  element at the end of the list.

Resolution order: per-assert `match_by` > asset `[list_keys]` > **built-in map**. Combobulate
ships built-in list keys for well-known files (`.pre-commit-config.yaml` repos → `hooks.id`,
GitHub workflow `jobs.*.steps` → `name`, …) — the same category of shipped knowledge as the
harness format-generation map. A dict-list assertion with no resolvable identity is a
validation error, not a silent hash comparison.

### File State Assertions

File existence/absence is a first-class assertion, because file state participates in
requirement and conflict handling:

```toml
# assets/assertions/packaging-state.toml
tags = ["python", "all-languages"]

[[require_file]]
path = ".editorconfig"
state = "present"
allow_empty = true               # An empty file satisfies the requirement
create = true                    # sync may create it (empty, or from if_file_missing
                                 #   content of assertions targeting it)
message = "EditorConfig is required by org tooling"

[[require_file]]
path = "setup.py"
state = "absent"
on_present = "conflict"          # conflict (default) | report
message = "Legacy packaging conflicts with the uv workflow"
```

- `state = "present"`: violation when missing (BOB311). With `create = true` and a
  sufficient grant, sync creates it; otherwise report-only.
- `state = "absent"`: violation when present (BOB312). **Combobulate never deletes the
  file** — absence violations are always resolved by a human (report or hard-stop conflict).
- File state also **gates other configuration**: any `[[assert]]`, `[[require_file]]`, or
  whole assertion asset may carry `when = { file_exists = "path" }` or
  `when = { file_absent = "path" }`. An ungated path whose `when` is false is simply not
  evaluated — the mechanism for "the state of a file decides whether a configuration path
  applies at all."

### Mismatch Semantics: Drift by Default

When an asserted key exists with a different value, the default is **unapplied drift** —
the same classification as any other divergence:

- Grant `enforce`: `sync` overwrites the value; `check` reports BOB304 until it does.
- Grant below `enforce`: reported, never modified.
- No resolution record is required for ordinary drift — a mismatched value is routine,
  fixable divergence, and demanding ceremony for it would punish the common case.

Explicit per-assert overrides: `on_mismatch = "report"` (never fix, even at enforce) or
`on_mismatch = "conflict"` (always hard-stop). The conflict machinery is otherwise reserved
for:

1. **Upstream vs. upstream** — two upstreams asserting different values for the same key
   (hard stop, resolved in `resolutions.toml`).
2. **Consumer pins** — the consumer records "this value is deliberately ours":

```toml
# .combobulate/resolutions.toml
[[pins]]
key = "tool.ruff.line-length"
value = 100
reason = "Team standard predates org default"
```

A pinned key is never overwritten by sync regardless of grant; `check` reports it as a
recorded, acknowledged conflict (visible, not failing). Pins are the committed escape hatch
that keeps `enforce` upstreams honest without forking assets.

### Grant Bounds

| Grant | create missing key/file | fix mismatched value | report |
| --- | --- | --- | --- |
| suggest | no (reported) | no (reported) | yes |
| supply | yes | no (reported) | yes |
| enforce | yes | yes (unless pinned / on_mismatch=report) | yes |

Deny rules on the target path make the assertion inert. `check` under `enforce` exits
nonzero on unsatisfied assertions; under `suggest` it reports only.

### Format Handling

- **toml** — format-preserving editing (comments, ordering, whitespace of consumer content
  untouched; only asserted keys inserted/modified).
- **json** — minimal structural patch; re-serialized with detected indentation.
- **yaml** — full create/patch support. **Comment loss is accepted**: no mature
  format-preserving YAML editor exists in Rust, and the alternative (report-only) would
  concede the most common assertion targets (pre-commit, workflows). The caveat is
  documented prominently: comments adjacent to patched nodes may be lost; comments
  elsewhere are preserved on a best-effort basis. Patches stay minimal to bound the
  blast radius.
- **lines** — verbatim line presence (whitespace-trimmed comparison); creation appends at
  end of file; nothing else is read or touched.

### Ensure and Drift Semantics

Assertions are predicates, not snapshots. `check` evaluates each assertion against the
current file: satisfied / unapplied. There is no per-file ownership and no record of prior
patches — a consumer may reorganize, reformat, or extend the file freely; only asserted
keys are examined. An assertion whose upstream is deselected simply stops being evaluated:
asserted keys are consumer-owned content and are NOT divested (removal of a
previously-asserted value is a human decision — `check` lists formerly-asserted keys
informationally during divest planning). `require_file` state assertions follow the same
rule: divesting the upstream stops the evaluation; it never deletes or creates files.

### Diagnostics

Assertion findings carry stable BOB3xx codes (see Diagnostics draft): BOB302 missing key,
BOB304 value mismatch, BOB306 missing list element, BOB311 required file absent, BOB312
forbidden file present. Suppression is per-code + per-key via `[ignore]` in the consumer
config. Every finding includes an apply-ready fragment (the exact TOML/YAML/JSON snippet or
element that would satisfy it), rendered from the same plan sync would apply.

## What We Would Like to Cover in the Future

- INI support, together with comma-separated-string values (a string that is semantically
  a list, e.g. flake8 `ignore` in setup.cfg) via a `treat_as = "comma-list"` value
  annotation.
- Regex/predicate value matching (`matches = "^3\\.(1[0-9])$"`) — once a concrete need
  appears; exact/membership/presence cover the known cases.
- AST-level assertions for non-config formats (e.g., "this CI workflow must contain a step
  invoking X").
- Format-preserving YAML patching, if the ecosystem produces a viable editor — which would
  retire the accepted comment-loss caveat.

## Relationship to Other Use Cases

- Upstream-vs-upstream assertion conflicts and pins → Use Case: Conflict Detection;
  recorded in `resolutions.toml`
- File-state gating (`when`) parallels → tag rules (requirements/conflicts) at the
  content level
- Grant ladder semantics → Use Case: Agent Definition Distribution (permission table)
- External permission files are a specialized, out-of-repo cousin → Use Case: External
  Permission Propagation
- Live-predicate evaluation is the purest form of → ensure semantics (Architecture
  Overview draft)
- Diagnostic codes and finding output → Diagnostics draft
- Worked examples → Examples draft (§2.4)
