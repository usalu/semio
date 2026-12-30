# MCP server of a session: memory and idle CPU, 30 December

Tags: **M** measured (who, when), **C** read from code, **G** guessed. Fleet now: about 46 servers on 15 Macs, 20.5 GB, mean about 450 MB (M, given with this task). No such server ran on this Mac at 09:22, so nothing new was measured. The figures are the Bun process only; the Rust server beside it is another 20 to 25 MB (M, `plan-compiler-volume-…md`, 28 Dec; 19 to 63 on 23 Dec).

## 1. What does one server need at least?

The client's pipe, the gateway state (the client's `initialize`, log level, subscriptions, open request ids), a running Rust server, its binary and model root paths, and a shared claim on each model copy it serves (C, `🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts`, `📦️component-models/🔗️copies`). The catalogue, staging and build code are needed only while something is prepared. A front with just this held **34 MB** with a stub for the Rust server, plus about 10 MB per 40 claims (M, `mcp-front-design.md`, 27 Dec).

## 2. Why about 450 MB?

One Bun process does both jobs, and nothing is unloaded after preparation.

| What holds it | MB | Basis |
|---|---|---|
| bare Bun / gateway module alone | 11 / 12 | M, 23 Dec |
| all loaded code, nothing prepared (stub), unchanged by a full GC | 127 | M, 27 Dec 09:45, hub |
| left from preparing: catalogue currency check, catalogue, model verification and hashing, staging | about 170 at the median 306, more above | M for the sum (inferred), shares **not found out** |
| model builds and catalogue passes run **inside** the server (`🛠️dev/🟦️.ts:468-476`) | probably the 1.1 to 1.5 GB cases | C for the path, G for the size |

Children: the Rust server, short `ps` runs, build tools while preparing. **Time is not the driver:** 287 MB after 34.5 h, 1526 MB after 3.9 h; three servers on g1-m10 sit at 124 to 126 MB after 1.5 h (M, `services-list-2026-12-30.md`). Size follows what the session did. The one list I saw growing without end is the gateway's `timers` (`:721`), far too small to matter (C).

## 3. Can it give memory back, and what uses CPU?

| Proposal or mechanism | In the code today |
|---|---|
| ends when the client closes the pipe (`gateway:819`) | live. It is the only end; no idle exit |
| shared model copies, so `products` is free (`component-models:117`) | live. Frees disk image, not memory |
| publication check admits only on change (`🌉️mcp/🟦️.ts:330`) | live |
| booking lowered once serving | live. Ledger only, frees no RAM |
| light front with a short-lived preparer (`mcp-light-front-stage`) | **not live**; held since 28 Dec (`next-stages.md:53`) |
| `mcp-idle-release-stage` (heavy part ends when quiet) | **not live**, replaced by the light front |
| no compile at server start (`server-never-compiles-at-start.md`) | **not live** (`🌉️mcp/🟦️.ts:286` still adds the build target) |
| one server for several sessions | does not exist |

`daemon-memory*.md` concerns the replica daemon, not these servers (its step A is not live: `.git` is still shared).

**Timers that run while idle** (C): every 1 s two capacity watchers (`🎫️gate/🟦️.ts:806`, `:839`); every 15 s the capacity heartbeat, which on macOS runs `ps` and reads the tree's footprint (`:750`), an orphan watch, and the publication check (two small file hashes, model heads; `🌉️mcp/🟦️.ts:131`); lease bookkeeping every 20 to 60 s. I guess these cost a few CPU seconds per hour, so they do **not** explain 35 to 130. **The rest is not found out** (GC and filesystem events are untested guesses). The old 15 s re-admission is repaired and the long-running servers of the 30 Dec list started after that landing (assuming it reached their machines).

## Recommendation

**Finish and land `mcp-light-front-stage`.** First settle its open question (does each preparer restart build, up to 9 GB per publication and session?), then type check, hub check and one real trial session with the main session's word. Not checked: whether the stage still fits live after the poll and copy landings.

**Expected gain (G, from the stub):** 34 to 50 MB per resting session, so 46 sessions hold about 2 GB instead of 20.5: **up to about 18 GB** across the fleet, less while preparers run. Only newly started servers gain. No real server has been measured in this shape.

In the same trial, record CPU seconds per hour and `footprint` of front and preparer: that settles the CPU question for the front, which still carries the watch and a booking. A smaller idle exit alone is not worth it.

## Addition by remote-cache-exec, 09:30: sizes come in steps (M, guards of the machines, one sample a minute since 08:08)

128 servers seen at least five times, by their last size: 5 below 150 MB, 90 between 200 and 300, 6 between 300 and 500, 27 at 500 and more. 74 of the 128 were younger than an hour when last seen: most servers belong to short sessions.

- About 125 MB: loaded, as measured with the stub. About 215 MB: the usual size after a start. 500 to 750 MB: after more work in the same process.
- Large steps come with work, not with time: g1-m03 810 to 1526 MB with 16.2 CPU seconds in 57 s; g1-m03 928 to 1467 MB with 18.8 CPU seconds in 62 s; g1-m02 238 to 469 MB with 12.5 CPU seconds in 115 s; g1-m02 469 to 663 MB with 25.6 CPU seconds in 61 s; g1-m02 666 to 1106 MB with 17.8 CPU seconds in 58 s; g1-m08 720 to 1111 MB with 15.0 CPU seconds in 53 s.
- The large ones then stay flat for hours. What was used for the work is kept (G: heap of the model builds and catalogue passes that run inside the server, `🛠️dev/🟦️.ts:468-476`).
- A smaller change than the light front (G): run those builds in a child process that ends. It would spare the step above about 215 MB, not the 215 MB themselves.
