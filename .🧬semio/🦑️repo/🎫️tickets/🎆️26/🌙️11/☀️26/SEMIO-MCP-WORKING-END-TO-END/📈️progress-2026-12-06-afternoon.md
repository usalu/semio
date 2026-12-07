# 📈️ Progress Report (2026-12-06 15:10)

Follows [📈️progress-2026-12-06-morning.md](📈️progress-2026-12-06-morning.md).

## Starting point (14:46)

Both project MCP servers (`repo`, `semio`) timed out at connect (30 s) in Claude Code.

## Found and fixed

| Problem | Fix | Write-up |
| --- | --- | --- |
| The seed launcher installed at 12:41 (Rust, from current source) had no route planner, so every verb went to the build door: `repo dev mcp stdio os` → `Unknown command "dev"`, `repo mcp` → `Unknown command "mcp"`, `repo --version` → internal error | The seed plans workspace / mcp / version / build routes; fixture vectors added; reinstalled. **`semio` now answers `initialize` in 0.55 s with the exact `.mcp.json` command** | [🔎️launcher-route-fix.md](🔎️launcher-route-fix.md) |
| The `ComputedImportSites` row of `🔌️providers/🟦️.ts` listed no roots, so the closure gate refused the computed provider require. Every component build (note, gis, stdio, stdio-text) stopped at the Cargo manifest check | The 9 designated provider modules are declared as roots. The retry still failed, so an agent is tracing the gate | [🔎️uncaptured-provider-require.md](🔎️uncaptured-provider-require.md) (in progress) |
| The flow harness could not expect JSON-RPC gateway error codes | `outcome()` reads `error.data.gatewayCode` | [🐍️probe-flow.py](🐍️probe-flow.py) |

## In progress

| Item | State |
| --- | --- |
| Nested `repo` children of the server's background refresh refuse with `pinAbsent` ("did not start from a sealed front door"). The server keeps serving its last published binary, but refreshes fail | Sonnet agent → [🔎️nested-partition-pin.md](🔎️nested-partition-pin.md) |
| `repo run repo-mcp:install` fails: "Closed captured runtime entry command required". `~/.local/bin/repo` (the full native command, which serves `repo mcp`) is missing | Sonnet agent → [🔎️repo-mcp-install.md](🔎️repo-mcp-install.md) |
| The four component models are withheld ("Exact complete model roster required"); they need a rebuild with the current tooling | Blocked by the provider require gate above |
| UI tools need an attached shell | Haiku agent is looking for a headless shell |

## Verified now

[🧪️flow-framework.jsonl](🧪️flow-framework.jsonl), run through the `.mcp.json` command: 15 of 17 steps passed. The 2 UI resources answer the documented retryable `PLUGIN_UNAVAILABLE` (no shell attached); the flow now expects that. Steps covered:

- `tools/list` (28 tools), `resources/list`, `prompts/list` and `prompts/get`;
- workspace and capability resources;
- `context_resolve` (en and de), `capabilities_search` and `capabilities_describe`;
- `artifact_open` and `artifact_snapshot`, and the history resource;
- `inference_list` and `conversation_reply`.

`claude mcp list` reports both project servers as "pending approval". Approving them is the user's step.
