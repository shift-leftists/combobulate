---
inclusion: manual
---
# Use Case (Draft): Skill and MCP Server Dependency Resolution (Capability Provisioning)

## Problem

A distributed skill or agent declares that it requires specific MCP servers (or other
infrastructure) to function. When a project adopts that skill, combobulate must ensure the
required infrastructure exists in the consumer's configuration, is correctly configured, and
satisfies version constraints.

## Examples

- A "database migration" skill requires the `postgres-mcp` server with specific connection
  args. Adopting the skill should provision the MCP server entry in `mcp.json`.
- A "documentation writer" agent requires the `context7` MCP server. If the consumer already
  has it configured, no action needed. If missing, provision it.
- A "cloud deployer" skill requires `aws-mcp-server` with specific IAM permissions documented.
  The provisioning can add the server config but must flag that IAM setup is manual.
- A skill requires MCP server version `>=2.0` but the consumer has `1.8` configured. That's
  a version conflict requiring upgrade or resolution.

## Transitive Dependencies

Skills can depend on other skills. MCP servers can have prerequisite tools (e.g., `uvx` must
be installed). The dependency graph is:

```
Agent → Skill → MCP Server → System prerequisite
```

Combobulate resolves this graph during `sync` planning and reports what needs to be provisioned
at each level.

## Provisioning vs. Assertion

- **Provision**: the consumer has nothing; combobulate adds the full configuration entry.
- **Assert**: the consumer has something; combobulate verifies it satisfies constraints.
- **Conflict**: the consumer has something incompatible; hard stop.

## Questions to Resolve

- How does the skill declare its MCP server dependency? (Inline in the skill definition?
  Separate manifest?)
- What happens when two skills require the same MCP server with different args/versions?
- Can combobulate actually install system prerequisites, or only report what's missing?
- How are version constraints expressed for MCP servers? (semver? hash? "latest"?)
- What permission level is required for an upstream to provision infrastructure in a consumer?
- How does rollback work when a skill is divested — does its MCP server get removed?
- What about MCP servers that require secrets (API keys, tokens)? How does this interact with
  credential handling?

## Relationship to Other Use Cases

- Version conflicts on MCP servers → Use Case: Conflict Detection
- Credential requirements → existing transport/credentials model
- Agent definitions declare skill deps → Use Case: Agent Definition Distribution
- Asserting keys exist in mcp.json → Use Case: Config Assertion
