# MCP server memory on the workers (2026-12-23)

## What runs
Per agent session (`.mcp.json` / `.codex/config.toml`, server `semio`): `repo dev mcp stdio os …` -> `bun 📜️script.ts dev mcp stdio os` (TypeScript gateway) -> `semio-os-mcp stdio` (Rust).

Warden records of the workers, one read (footprint MB):

| Process | MB |
|---|---|
| bun gateway | 198 to 750, mostly 200 to 300 |
| `semio-os-mcp` child | 19 to 63 |
| g1-m22: 8 gateways started in the same second, 18.9 h old, ~780 CPU s each, no native child listed | 286 to 301 each, ~2.3 GB together |

The weight is the gateway, not the Rust server. This hub runs no `semio` server now, only `repo mcp` pairs (~3 MB and 30 to 39 MB, `footprint`).

## What the gateway keeps
Import cost alone (`footprint`, this hub): bare bun 11 MB, gateway module 12, root script 31, root script + MCP host module 77. The rest of the 200 to 750 MB is held after running (capacity, staging, catalog). Not heap-profiled, so which objects is unknown.

## Leftovers: `leaked-processes` does not see them
1. The warden classes the gateway as kind `script`, which is not in `leakedProcesses.kinds`.
2. Its parent is the `repo` launcher, so it reads as `owner-alive` even when the session's client is gone.

No real leftover is proven: the warden records do not show the launchers' parents. A gateway normally ends on stdin EOF, so the g1-m22 group may well belong to living sessions.

## Stages (not landed; `base/` = live copies)
TypeScript and JSON only; no native install. They are independent.

### `~/.local/share/semio/mcp-leftover-stage` (can land at once)
`servers` and `launchers` patterns in the fleet-collect policy; the scan looks past `repo` launchers for stdio servers. 12 leak tests pass, existing ones included.

### `~/.local/share/semio/mcp-idle-stage` (needs the real run first)
New `🌉️mcp/📡️stdio/🛌️idle` front, entered from `📜️script.ts`. It holds the client's stdio; the full host is its child. `SEMIO_OS_MCP_IDLE_MILLISECONDS=0` switches it off.

Released after 10 quiet minutes **only while nothing on the host can be referred to again**:
* no open request or subscription;
* since it started, only pure methods (`initialize`, `ping`, the lists, `resources/read`, `prompts/get`, `completion/complete`, `logging/setLevel`) and the tools `capabilities_search` / `capabilities_describe`. Any other call or method (session, prepared action, transaction, job, approval, plugin tool) keeps the host for the rest of its life;
* no live os session under `~/.semio/agent/bridge/sessions` (the host offers it a bridge). A released host is started again when one appears.

After a restart the front re-reads the lists and sends `list_changed` when one differs and the server declared `listChanged`.

Tests: 12 pass (first call, release, next call, call during release, prepare + quiet time + follow-up on the same host, pinning, list-changed, live session, host death, one run with the official MCP SDK client). Run with a copy of the module, the SDK from `node_modules`.

**Not run:** type check, `land check`, the real server through the front.

### Real run (in the landing session's queue; it builds)
From a checkout or scratch mirror holding the stage (staged files as real files, bun resolves links to live):

```
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/fleet-native-mcp-idle-real-run.py" <root>
```

Success: exit 0 and the last line `result: SUCCESS`. It prints tree and front memory before and after release and the seconds of the first call after it.

## What this saves now
Only sessions that never did more than search or describe capabilities are released. A session that opened or prepared anything keeps its host as before. How many of the workers' sessions are of the first kind is not known.

## Limits
* Acts only on sessions started after it reaches the worker.
* The host still loads once at session start.
* A session that once touched state never releases; freeing it would need that state in the front or a server that can say it holds none (native change).
* The 8 gateways on g1-m22 are left alone.

## Release only the gateway, keep the native server (asked after the decision; not built)
The native server's pipes belong to the gateway that spawned it, so a new gateway cannot attach; the front would have to spawn `semio-os-mcp` itself from a launch recipe. The gateway also has duties for as long as the native server lives: it holds the leases that keep the component models and the publication admitted, owns the private executable copy and source snapshot, and builds missing component models. TypeScript would be enough, but it means moving that lifetime (`servePublishedMcpStdioV1`) into the front, not a version on top of `mcp-idle-stage`; what the front would weigh with the lease code loaded is not measured.

Seen while checking: the gateway already replaces the native server when the executable, catalog or component models change, so server-side state can be lost that way today.

## Share of sessions that only list, read or search
No figure for workers: their session transcripts are not in the store, and no record of MCP calls is shared. On this hub (not a worker), 0 of 13 Claude transcripts of the last 4 days called any `semio` tool, and there are no Codex sessions of those days.
