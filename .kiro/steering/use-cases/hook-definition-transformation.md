---
inclusion: fileMatch
fileMatchPattern: ".kiro/specs/**"
---
# Use Case: Hook Definition Transformation

## Scenario

An upstream provides agent hook definitions authored in YAML. The YAML source format is
human-friendly: it supports comments, allows minimal required fields, and implies defaults for
fields that can be derived. The consuming project receives the hook as canonical JSON after
transformation.

## Authoring Side

The upstream authors a hook in YAML with only the fields that carry intent:

```yaml
# Managed steering file edit detection hook
version: "1"
hooks:
  - name: "Managed steering file edited"
    trigger: "PostFileSave"
    matcher: ".kiro/steering/**"
    action:
      type: "agent"
      prompt: |
        A managed steering file was edited directly...
```

Fields like `id`, timestamps, schema version metadata, or canonical ordering are not authored.
They are implied by the transformation process or derived from the content.

## Transformation Behavior

During sync planning, the YAML source is transformed to canonical JSON output:

1. The YAML is parsed (comments are discarded — they are for authors, not consumers).
2. Implied fields are injected based on transformation rules (e.g., an `id` derived from the
   hook name, a schema version injected from the current transformation version).
3. The result is serialized as JSON with deterministic key ordering, 2-space indentation,
   literal non-ASCII, and a trailing newline.
4. The output bytes are what get compared against the target for drift detection.

## Upgrade Path

When the transformation procedure is upgraded (e.g., a new required field is added to the
schema, or the canonical ordering changes), all consuming projects receive the updated output
on their next sync — without the upstream needing to re-author the YAML source. The
transformation version is the version of the output format, not the source.

## Key Properties

- Source format: YAML (human-authored, commentable, minimal fields)
- Output format: JSON (canonical, deterministic, machine-comparable)
- Application mode: overwrite (the output replaces the target file entirely)
- The transformation is pure: same source + same transformation version = same output bytes
- Drift is detected against the transformed output, not against the YAML source
