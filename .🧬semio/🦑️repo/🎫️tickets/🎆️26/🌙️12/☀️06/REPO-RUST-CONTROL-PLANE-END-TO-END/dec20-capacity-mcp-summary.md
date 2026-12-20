# December 20 MCP Capacity Summary

The repo MCP registry derives the optional `summary` boolean from the native capacity status command catalogue. With `summary: true`, the existing JSON binding sends `capacity status --json --summary` and the normal structured result path carries the resulting object. Omitted or false `summary` keeps the full JSON response. Pressure history alone continues to select its existing command and response.

The MCP tool policy now declares that `summary` and `pressure_history` cannot both be true. The advertised input schema expresses that rule, and argument planning rejects the combination before child execution. An explicitly false companion flag remains valid. Agent attribution and the native capacity route were unchanged.

Run `20261220T040254597Z-16654-gkrd77` validated the authored MCP policy with Ajv, confirmed the authored and embedded capacity status catalogue rows agree, and matched all 158 fixture verdicts with the existing independent TypeScript/Ajv oracle. The new vectors cover ordinary and agent-attributed summary, disabled flags, the conflict, and invalid null and string values. Scoped diff whitespace passed in `20261220T040254594Z-16655-yryuyb`.

The native `semio-framework-repo-mcp::invocation::tests::neutral_build_invocations` test consumes the same fixture and checks argv, environment, agent identity, and the conflict diagnostic. It remains unrun. No additional compiler, installer, deployment or Dashboard launch occurred.
