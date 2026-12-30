# Leftover `dev mcp stdio os` servers on the workers

Read only. Nothing on any worker was ended or changed.

## Question 1: the servers (29 December 14:17)

| machine | pid | age min | MB | parent pid | parent lives | pipe open | session dead |
|---|---|---|---|---|---|---|---|
| g1-m02 | 7144 | 31 | 624 | 15718 | yes (not reparented) | not provable from here | not provable from here |
| g1-m02 | 49518 | 44 | 524 | 49517 | yes (not reparented) | not provable from here | not provable from here |
| g1-m02 | 56127 | 43 | 532 | 56126 | yes (not reparented) | not provable from here | not provable from here |
| g1-m02 | 61745 | 4 | 675 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m02 | 64654 | 2 | 556 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m02 | 15074 | 27 | 540 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m22 | 75812 | 72 | 561 | 75807 | yes (not reparented) | not provable from here | not provable from here |
| g1-m22 | 94186 | 24 | 197 | 42967 | yes (not reparented) | not provable from here | not provable from here |
| g1-m22 | 44272 | 2 | 219 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m22 | 44514 | 2 | 210 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m22 | 46055 | 2 | 208 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m21 | 19185 | 89 | 672 | 19178 | yes (not reparented) | not provable from here | not provable from here |
| g1-m21 | 44450 | 59 | 560 | 44449 | yes (not reparented) | not provable from here | not provable from here |
| g1-m21 | 19420 | 28 | 255 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m08 | 25658 | 86 | 122 | 25657 | yes (not reparented) | not provable from here | not provable from here |
| g1-m08 | 25904 | 86 | 118 | 25902 | yes (not reparented) | not provable from here | not provable from here |
| g1-m08 | 65525 | 116 | 277 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m08 | 18813 | 39 | 124 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m08 | 39346 | 30 | 124 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m10 | 12163 | 106 | 190 | 12159 | yes (not reparented) | not provable from here | not provable from here |
| g1-m10 | 35639 | 17 | 198 | 14663 | yes (not reparented) | not provable from here | not provable from here |
| g1-m10 | 42497 | 17 | 121 | not in the record | not provable from here | not provable from here | not provable from here |
| g1-m10 | 46996 | 17 | 116 | not in the record | not provable from here | not provable from here | not provable from here |

Sources: `origins/g1-mXX/memory.json` (`tree` has parent pids, `subjects.top` only sizes; both list the largest processes, so small servers may be missing) and `repo fleet mesh call g1-mXX status` (one call at a time; `orphans` 0 on all five) and `log` (m02; nothing about these servers).

- No session is proven dead. A listed parent pid other than 1 says the direct parent (the `repo` launcher) still runs, not that the client program behind it still has the session.
- Whether the pipe is open cannot be seen: no read-only verb and no store file lists file descriptors.
- On each of the five machines one ChatGPT app runs with 35 to 55 processes. That the app keeps one server per open session, so these are quiet living sessions, is a guess that fits, not a finding.

## Question 2: by the code

Server: `📜️script.ts:162` (early stdin) → `🎛️commands/🛠️dev/🟦️.ts` `runMcpOs` → `💻️os/🔨️modules/🌉️mcp/🟦️.ts` `servePublishedMcpStdioV1` → `📡️stdio/🚪️gateway/🟦️.ts` `serveWarmMcpGateway` → native child `semio-os-mcp`. The shared client folder `💻️client/🔌️mcp` is not on this path.

| event | what happens |
|---|---|
| stdin ends | gateway `client.on("close")` → `stop(0)`: staging aborted, native children get end of input, then SIGTERM and SIGKILL (250 ms steps); the gateway promise resolves once children, settlements and startups are done |
| parent killed | nothing watches the parent; it works only through the end of stdin |
| SIGHUP, SIGTERM, SIGINT | gateway `stop(143)` (`process.once`), and the root script's termination handlers |

**Cause of a server that cannot end** (by reading, reproduced in a test): nothing bounds the shutdown and nothing calls exit. `🌉️mcp/🟦️.ts`, the `finally` of `servePublishedMcpStdioV1` (about lines 472 to 488), awaits the preparation (`Promise.allSettled([preparing])`), the component readers and `capacity.close()` without a limit, and `runMcpOs` only sets `process.exitCode`, so any live timer, child or lease keeps the process. Poll timer and file watcher are cleared on stop; the readers' abort signal is only aborted when nothing was acquired (`if(!acquired) stopped.abort()`), so a reader waiting for a writer's lease after that waits on. Which of these, if any, holds a server on the workers is not known.

## Repair: stage `~/.local/share/semio/mcp-ends-with-its-session-stage`

- New `📡️stdio/🚪️gateway/🛫️departure/🟦️.ts`: when stdin ends, an unreferenced 15 s timer starts; if the process still lives then, it says so in English and German, ends its child process trees and exits. A quiet open pipe arms nothing; no parent is polled.
- New `🛫️departure/🧬️schema/🔣️.json`: the bound and the texts.
- `📡️stdio/🚪️gateway/⏳️early/🟦️.ts`: arms it for `process.stdin` (two lines); `📜️script.ts` is not touched.
- New tests `🛫️departure/🧪️tests`: `🟦️.ts`, `🔣️.json`, `👶️server.ts` (the real early input and gateway with a preparation and a child that ignore every stop), `👶️parent.ts`.

| run (plain `bun test` in a scratch symlink tree, not `repo stage test`) | result |
|---|---|
| without the implementation wired in (live early input) | 2 pass, 2 fail: pipe closed and parent killed leave the server running |
| with the stage | 4 pass, 0 fail, 55 s |

Not run: `repo stage test`, typecheck, the existing gateway tests, a real `dev mcp stdio os` start, Windows (the test observes with `ps`), Linux.

Limits: a server that is busy without returning to its event loop is not ended by a timer. A forced exit skips the removal of the server's temporary binary copy. `mcp-light-front-stage` (pending) starts the same early input, so it gets the bound; `mcp-idle-release-stage` (pending) releases idle gateways, which is the matter for quiet living sessions.
