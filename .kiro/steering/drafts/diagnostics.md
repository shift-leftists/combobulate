---
inclusion: manual
---
# Draft: Diagnostics — BOB Codes and Finding Output

## Purpose

Every violation, drift item, advisory, and warning combobulate emits carries a stable
diagnostic code (`BOB###`). Codes make CI output grep-able, suppressions precise, docs
auto-generatable, and behavior contractual: a code's meaning never changes once released.
Combobulate is not a flake8 plugin and never will be — codes exist for combobulate's own
output surfaces (CLI, `--format json`, pre-commit/prek hooks, CI annotations), not for a
linter framework.

## Code Space

`BOB` + three digits. The hundreds digit is the subsystem; ranges are reserved even where
currently sparse. Numbers are append-only: never renumber, never reuse a retired code.

| Range | Subsystem | Examples |
| --- | --- | --- |
| BOB0xx | CLI / usage | BOB001 unknown subcommand (exit 2) |
| BOB1xx | Consumer configuration | BOB101 invalid config, BOB102 grant exceeds catalog ceiling, BOB103 missing required catalog opt-in, BOB110 upstream requests more than granted |
| BOB2xx | Resolution / selection / transport / planning | BOB201 upstream unreachable, BOB202 tag rule conflict, BOB203 unknown tag selected, BOB210 clone limit exceeded, BOB230 redaction no longer applies (anchor not found), BOB231 redaction anchor ambiguous, BOB240 requested variant unavailable (strict fallback) |
| BOB3xx | Assertions & file state | BOB302 asserted key missing, BOB304 value mismatch, BOB306 missing list element, BOB308 list identity unresolvable, BOB311 required file absent, BOB312 forbidden file present |
| BOB4xx | Permissions | BOB401 permission policy drift, BOB421 permission block violated, BOB430 permission test failed (patch aborted) |
| BOB5xx | Advisories / gate / staleness | BOB501 staleness floor exceeded, BOB503 blocking advisory active, BOB510 advisory freshness unknown (fail-mode dependent) |
| BOB6xx | Divestment | BOB601 orphaned asset (will be divested), BOB602 deprecated upstream asset (scheduled removal), BOB603 divest blocked by dependent |
| BOB7xx | Conflicts | BOB701 upstream-vs-upstream value conflict, BOB702 pinned value differs from upstream, BOB703 destination collision |
| BOB8xx | Executable-asset / security lints | BOB801 network-to-shell pattern in hook, BOB802 command outside allowlist, BOB803 path escapes workspace root, BOB804 inline secret in MCP env |
| BOB9xx | Internal / reserved | — |

Severity is orthogonal to the code (the same BOB304 is an error under `enforce`, advice
under `suggest`). A finding's severity comes from the grant/advisory math at evaluation
time; the code identifies *what*, not *how bad*.

## The Finding Model

One finding = one addressable fact. Fields:

```json
{
  "code": "BOB304",
  "severity": "error",
  "classification": "unapplied",
  "upstream": "org-platform",
  "file": "pyproject.toml",
  "path": "tool.ruff.line-length",
  "message": "asserted key has a different value: 100 (expected 120)",
  "fragment": "[tool.ruff]\nline-length = 120",
  "remediation": "combobulate sync --upstream org-platform"
}
```

- `fragment` is the **apply-ready snippet**: the exact minimal content that would satisfy
  the finding, rendered from the same immutable plan that sync would apply — plan/apply
  separation expressed as UX. For a missing pre-commit element it's the YAML element; for a
  missing steering file it's the destination path (content elided over a size threshold);
  for a file-state finding it's empty.
- `remediation` is the exact command that resolves it, when one exists (sync, divest,
  advisory ack, upgrade). Findings a command can't fix (pins, absent-file conflicts) name
  the human action instead.

## Output Surfaces

Human (default; one line per finding, fragment indented, grep-able prefix):

```
pyproject.toml: BOB304 tool.ruff.line-length has a different value (100 → 120)
    [tool.ruff]
    line-length = 120
.pre-commit-config.yaml: BOB306 missing list element in repos (match hooks.id=black)
    - repo: https://github.com/psf/black
      rev: 24.1.0
      hooks: [{ id: black }]
setup.py: BOB312 forbidden file present — Legacy packaging conflicts with the uv workflow
Summary: 2 unapplied, 1 conflict. Run: combobulate sync
```

Machine: `--format json` emits the finding array verbatim (stable schema, versioned with
the config schema). CI annotations (GitHub/GitLab problem-matcher formats) are derived
from the JSON shape, not separately maintained.

`sync` reports the same findings with `fixed: true` where it applied them — check and sync
share the finding model exactly as they share the plan.

## Suppression

Suppressions live in the consumer config `[ignore]` and are addressed by code plus the
narrowest applicable scope key:

```toml
[ignore]
codes = [
    { code = "BOB304", file = "pyproject.toml", path = "tool.ruff.line-length" },
    { code = "BOB602", upstream = "org-platform" },
]
```

- A bare `{ code = "..." }` with no scope suppresses globally — allowed but reported by
  `combobulate config show` as a broad suppression (loud, reviewable).
- Suppressions never apply to BOB8xx security lints at `supply`-level distribution or to
  BOB503 blocking advisories — those have their own explicit flows (consumer allowlist
  edits; advisory acks with reason + expiry). A suppression that targets them is a
  validation error, not a silent no-op.
- Pins (`[[pins]]` in resolutions.toml) are NOT suppressions — a pin converts BOB304 into
  BOB702 (visible, acknowledged, non-failing). Suppression hides; pinning records.

## Stability Contract

- Docs for every code auto-generate from the code registry (single source in the
  diagnostics crate).
- Adding a code: append within the subsystem range. Changing meaning or renumbering:
  never. Retiring: the number is tombstoned, documented, and not reused.
- `--format json` schema changes follow the same versioning as the consumer config schema
  (newer combobulate reads older expectations; older combobulate rejects newer with a
  version message).

## Relationship to Other Drafts

- Assertion codes and fragments → Use Case: Config Assertion
- Advisory/gate codes → Use Case: Cooldown-Gated Sync
- Permission codes → Use Cases: External Permission Gates / Propagation
- Security lint codes → Security Model draft (executable asset class)
- Ensure classifications map onto codes → Architecture Overview draft
- Suppression config and pins → Consumer Configuration draft (`[ignore]`, resolutions)
