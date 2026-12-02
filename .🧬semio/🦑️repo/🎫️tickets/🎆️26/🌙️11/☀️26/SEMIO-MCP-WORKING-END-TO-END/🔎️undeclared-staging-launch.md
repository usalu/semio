# Undeclared original Repo build selection after mode-suffixed staging

## Root cause
`servePublishedMcpStdioV1` stages `${target}:${mode}`, but the issued invocation's `capabilities.launches` for `dev mcp stdio os` were born in `rootDevMcpBuildRequestsV1` (`🛠️dev/🌱️birth/🟦️.ts`) as bare `["run", target, "--output=stream"]`, with the binary target duplicated in `🌱️birth/🧬️schema/🔣️.json` (`Protocol.buildTarget`). `readOwnedBuildInvocationV1` (`🏗️build/📥️caller`) requires an exact match, so every staged request was refused. Second defect: the dev `stage` callback compared `target === MCP_BINARY_TARGET`, which can never hold for a suffixed target, so the in-process native build branch was bypassed.

## Fix (one source of truth)
- New `🌉️mcp/📦️binary/🎯️staging/🟦️.ts`: `MCP_BINARY_TARGET`, `MCP_STDIO_BUILD_MODE_V1`, `mcpStagingTargetV1(target, mode)`, `isMcpBinaryStagingTargetV1(staged)`. `📦️binary/🟦️.ts` re-exports the constants.
- Launcher uses `mcpStagingTargetV1`; birth derives its launches with the same function and the mode from `rootDevMcpBuildModeV1(environment)` (`SEMIO_BUILD_MODE ?? prototype`, validated by `readBuildMode`), and throws if a descendant's mode differs.
- `Protocol.buildTarget` removed from the birth schema; dev `stage` uses `isMcpBinaryStagingTargetV1`.
- No unsuffixed compatibility.

## Tests
- Birth: new test asserts launches contain exactly the mode-suffixed requests and not the bare ones, for prototype and release; the language-agnostic `🧫️fixtures/🔣️.json` cases are checked for both modes (targets suffixed per mode).
- Publication test: launcher-staged target equals `mcpStagingTargetV1(row.target, row.mode)` for all six vectors (extracted function gets the real helper injected).
- `repo test-file`: publication 24 pass / 0 fail. Birth: 15 pass, 1 fail; the failure ("graph-free playground stages exactly the missing components", expects no `gis`) is playground GIS fixture work from a peer, unrelated to MCP.
