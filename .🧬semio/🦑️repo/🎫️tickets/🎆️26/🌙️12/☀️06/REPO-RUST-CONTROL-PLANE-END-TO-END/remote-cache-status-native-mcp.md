# Structured remote cache status over native MCP

The authored MCP exposure now binds `remote-cache status --json`. The current native command already supports JSON. The previous tool invocation omitted the flag, so the MCP runner returned human-readable stdout without structured status data. The JSON flag is owned by the tool. Callers cannot override it or send a mutation flag.

The production change is in [the MCP build surface policy](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🖼️assets/🏗️build-surface.json). The shared build-surface vectors record the exact argv and both refusal cases. The native status owner already defines the closed report schema.

Repo run `20261217T042209222Z-53113-7e9e05` linked the current Rust MCP wire and server with authenticated retained archives under a 384 MiB reservation. The actual stdio server discovered the tool as a native read-only operation, passed `remote-cache status --json` to the fixture child, and exposed its report through `structuredContent.data`. Ajv independently validated the advertised input schema, rejected both overrides, and verified the emitted report against the authored native status schema.

The focused driver substitutes the fixture child for an installed Repo command. Its generated pattern function fails if any test enters argument regex matching, which these status inputs never require. The proof did not redeploy the installed MCP server or contact a remote cache.
