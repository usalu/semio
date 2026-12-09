# Sealed Provisioning

## Root cause
`provisionRootDependenciesV1` spawned `bun <root>/🏗️build/📜️script.ts repo dependencies ensure` (the `repo` command module of the root registry), the live build implementation, instead of the sealed door entry.

## Change
- `🎛️commands/🗂️registry/🥾️provision/🟦️.ts`: new `provisionCommandLineV1(root)` reads `implementation.entries.build` (`script`, `prefix`) of the launcher registry and yields `[<root>/<script>, ...prefix, "dependencies", "ensure"]`; provisioning uses it. Ports, progress, stamp, and cancellation (`runOwnedCommand` with signal, `process.execution.cancelled` rethrows the signal reason) are unchanged.
- Test `🎛️commands/🗂️registry/🧪️tests/🟦️.ts` asserts the child command line against the language-agnostic fixture field `provisionCommandLine` in `🧪️tests/🔣️.json` (door script, `repo`, `dependencies`, `ensure`) and against `provisionCommandLineV1`.

## Other call sites
Grep of `🏗️build/📜️script.ts` spawns: no other live-script spawns in `🎛️commands/` or `🌉️mcp`. `stageMcpBinaryAsync` and `runMcpRepoChildV1` start the `repo` tool binary (`startToolV1("repo", ...)`), i.e. the front door, so nothing to route.

## Verification
- `bun test ./…/🗂️registry/🧪️tests/🟦️.ts` (pinned bun): 70 pass, 0 fail.
- Probe `repo dev mcp stdio os …` with mcp_call.py: log shows "running `repo dependencies ensure`", `[dependencies]` child complete, "Dependencies ready after 5.8 s; starting dev."; no "dependencies failed" or "refresh failed"; initialize ok and tools/list returned. Log: `🗑️generated/provision-probe-err.txt` (the single BrokenPipe line is from my `head` closing the pipe). The run then waited on capacity for the native publication build (memory), outside this change.
- No promote was run (8 component processes were running).
