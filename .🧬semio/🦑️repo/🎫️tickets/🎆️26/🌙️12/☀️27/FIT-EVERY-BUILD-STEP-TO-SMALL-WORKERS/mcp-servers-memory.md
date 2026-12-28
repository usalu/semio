# Why some MCP server processes take 1.5 to 3.3 GB

Investigation only, 2026-12-28. Nothing in the tree was changed except this file. No server, daemon or foreign process was started, inspected or signalled.

## Answer in short

**The cause is not known.** No code was found that keeps gigabytes. What is known:

- The large servers are **busy all the time**. g1-m15 pid 1105 used 66 % of a core over 20 minutes, g1-m22 pid 67653 25 %. A quiet server uses 1 to 2 %.
- Size does **not** follow age. Servers 35 h old stay at 0.2 to 0.35 GB. Some young ones jump (g1-m20 6173: 627 to 1073 MB, g1-m08 89226: 238 to 769 MB).
- So something in the large ones keeps working, and its memory is probably the live set of that work, not a leftover.

Weak lead (maybe 30 % sure): the 15 second re-admission of the published binary piles up (below). It does not explain why one server on a machine does it and its sibling does not.

## Table

From `/Users/Shared/semio-store/v1/origins/<machine>/memory.json`, sampled every 30 s for about 20 minutes. MB on macOS is `phys_footprint` of the process (`…/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts:346`), so it includes compressed and swapped pages. Children are not in it. g1-m09 published no `memory.json`. The record lists only the top processes of a machine, so some servers and children may be missing.

| machine | pid | age | MB (last) | MB range | CPU, whole life | CPU, last ~20 min |
|---|---|---|---|---|---|---|
| g1-m15 | 1105 | 15.5 h | 3105 | 2905–3303 | 43 % | 66 % |
| g1-m22 | 67653 | 10.9 h | 2466 | 2411–2601 | 22 % | 25 % |
| g1-m17 | 1665 | 14.9 h | 1453 | 1450–1457 | 11 % | 4 % |
| g1-m02 | 86854 | 13.9 h | 826 | 823–851 | 11 % | 2 % |
| g1-m20 | 6173 | 1.1 h | 748 | 627–1073 | 9 % | 8 % |
| g1-m06 | 49895 | 1.4 h | 744 | 664–970 | 7 % | 8 % |
| g1-m07 | 34515 | 10.6 h | 678 | 677–690 | 2 % | 2 % |
| g1-m15 | 27849 | 11.6 h | 591 | 590–604 | 2 % | 2 % |
| g1-m17 | 71644 | 14.0 h | 590 | 581–590 | 3 % | 2 % |
| g1-m21 | 13639 | 0.9 h | 570 | 557–765 | 5 % | 5 % |
| g1-m20 | 377 | 14.1 h | 549 | 549–558 | 2 % | 1 % |
| g1-m08 | 89226 | 0.2 h | 526 | 238–769 | 12 % | 9 % |
| g1-m20 | 15705 | 13.9 h | 521 | 516–521 | 2 % | 1 % |
| g1-m20 | 10466 | 14.0 h | 517 | 515–525 | 2 % | 1 % |
| g1-m08 | 48054 | 0.7 h | 504 | 501–512 | 3 % | 1 % |
| g1-m17 | 25804 | 14.7 h | 499 | 495–503 | 2 % | 2 % |
| g1-m17 | 30057 | 14.2 h | 498 | 489–498 | 2 % | 2 % |
| g1-m21 | 7374 | 0.9 h | 443 | 434–443 | 4 % | 1 % |
| g1-m15 | 70699 | 12.2 h | 355 | 351–359 | 2 % | 2 % |
| g1-m16 | 38433 | 35.1 h | 352 | 351–358 | 2 % | 2 % |
| g1-m16 | 64868 | 36.3 h | 306 | 305–313 | 2 % | 2 % |
| g1-m16 | 64867 | 36.3 h | 303 | 303–311 | 2 % | 2 % |
| g1-m22 | 7280 | 35.7 h | 303 | 299–306 | 1 % | 1 % |
| g1-m15 | 8023 | 9.8 h | 238 | 238–246 | 2 % | 2 % |
| g1-m15 | 6971 | 9.8 h | 231 | 231–231 | 2 % | 2 % |
| g1-m22 | 13018 | 34.5 h | 221 | 220–222 | 1 % | 1 % |
| g1-m20 | 82909 | 0.1 h | 218 | 208–218 | 6 % | - |
| g1-m06 | 35594 | 0.6 h | 211 | 205–211 | 2 % | 2 % |
| g1-m11 | 70971 | 29.5 h | 209 | 209–220 | 1 % | 1 % |
| g1-m21 | 29481 | 0.8 h | 205 | 205–206 | 3 % | - |
| g1-m11 | 19928 | 17.5 h | 204 | 204–209 | 2 % | 1 % |
| g1-m11 | 40599 | 22.5 h | 203 | 202–203 | 2 % | 1 % |
| g1-m11 | 40601 | 22.5 h | 203 | 203–215 | 2 % | 1 % |
| g1-m11 | 98361 | 9.8 h | 202 | 202–215 | 2 % | 1 % |
| g1-m11 | 57152 | 10.1 h | 200 | 199–210 | 2 % | 1 % |
| g1-m11 | 16742 | 10.5 h | 196 | 195–196 | 2 % | 1 % |
| g1-m22 | 39567 | 27.2 h | 188 | 188–195 | 1 % | 1 % |
| g1-m18 | 48305 | 0.8 h | 185 | 185–186 | 2 % | 1 % |

## What lives for the whole run

Path of the start: `📜️script.ts` (early stdin, capacity) → `🎛️commands/🛠️dev/🟦️.ts:324 runMcpOs` → `🌉️mcp/🟦️.ts servePublishedMcpStdioV1` → `📡️stdio/🚪️gateway/🟦️.ts serveWarmMcpGateway` → native child `semio-os-mcp` (20 to 25 MB, its own process). The catalog and the tools live in the native child, not in bun.

| what | where | bound | size |
|---|---|---|---|
| Re-admission of the published binary: `setInterval` 15 s plus `fs.watch`, then `serveUsable` | `🌉️mcp/🟦️.ts:127-141, 261-281, 317-339` | **no guard against a run already going**; runs queue behind `componentAdmissions` (:228) | churn, not kept data |
| `publications`, `attempts` promise lists | `🌉️mcp/🟦️.ts:223-224` | none, never removed | about 2 entries per poll; small (read) |
| Abort listeners on the long-lived `stopped.signal` | `🏃️process/🟦️.ts:509`, called by `phase()` | none, never removed | about 2 per poll; a few MB at most after a day (guess, not measured) |
| Writes to client stdout and child stdin without backpressure | `gateway/🟦️.ts:713, 734` | none | only grows if the reader stops reading |
| Gateway `queue`, `forwarded`, `failures`, `deadlines` | `gateway/🟦️.ts:107-127` | emptied in normal use | small |
| Output of staging children (`repo run …`) | `📦️binary/🟦️.ts runMcpRepoChildV1` | 8 KiB line buffer per stream | small. **A cargo log collected as one string does not happen on this path.** |
| Playground catalog, component model builds | `🎮️playground/🧱️stages/🟦️.ts:55-75` | run in children | their memory is not in the figure |
| Cargo source fingerprint | `…/🦀️fingerprint/🟦️.ts` | worker thread, ends after one answer | freed (see test 3) |
| Toolchain seal check inside each poll | `🦀️rustup/📥️installation/🟦️.ts:103` | 32768 entries, 16 MiB | here 4873 entries, 797 KB |
| Module graph | dynamic imports | fixed | the 0.2 GB floor is at least partly this (guess) |

Note on the watcher: it watches `dirname(held.path)`, and `held.path` is the **pinned copy** in `pinned/…/<digest>/`. A new build is published elsewhere, so the watcher should never see it; only the 15 s poll does (read, not tested).

## What differs between sessions

- Whether staging succeeded: after a failed stage (`:286`) no watcher and no poll are set up.
- A missing component model reported by a tool call starts `models()` (`:341-`): reads the catalog outputs (bound 64 MiB), hashes the generator sources, replays the catalog receipt, maybe runs the catalog stage in a child.
- Every start runs a preparation for the native binary (`:283-285`), in-process apart from cargo itself. If the sources keep changing, it repeats a bounded number of times (`flight.ts`). In a shared live tree this is likely (guess).
- Which of these happened in the large processes cannot be seen from outside.

## Measured (on g1-server, own `bun` processes, load about 90)

1. `rustupToolchainSealV1` on the real `seal.json`, 200 times in a row: about **220 ms CPU per check**; RSS 54 to 77 MB, JS heap flat 6 to 8 MB. No leak, not gigabytes. One such check every 15 s is about 1.5 % of a core, which fits the quiet servers.
2. Allocate, release, force GC:

| data | live | after GC: footprint | after GC: RSS |
|---|---|---|---|
| 30000 strings of 8 KB | 305 MB | 8 MB | 317-353 MB |
| 8 parsed JSON lists of 30000 rows | 87 MB | 9 MB | 103-123 MB |
| one 250 MB string | 255 MB | 5 MB | 265-361 MB |

So Bun on macOS **does** give memory back as the fleet counts it (footprint), though RSS stays high. A high level made only of freed memory is unlikely. Caveat: in later rounds live data showed only 7 MB footprint, so reused pages seem not to be charged again; footprint can be too low, not too high. Fragmented heaps were not tested.

3. 20 worker threads with 200 MB strings each, one after another: footprint stays 6 to 11 MB.

## Only read, not measured

Everything in the table of kept things except the seal check and the worker. A whole poll was **not** run: it takes leases and writes pin folders in the live store. The source fingerprint was not run (it may call cargo). The component model reading was not run (this machine has no published models). `catalogReceiptCurrentV1` was not run (the catalog here has no receipt).

## Proposed repairs, by effect

1. **Make each server say what it does.** A stderr line every minute, or a small record beside `memory.json`: phase (staging, serving, model build), poll count and duration, queued polls, `process.memoryUsage()`, `bun:jsc` `heapStats()` with the top object types. Without this the cause stays a guess. Cheapest and first.
2. **Do the expensive work in short children.** Preparation, admission and model work end with their process; the long process keeps only the relay. This touches the light front (`mcp-light-front`, remote-cache-exec): a light front gets this for free. Not designed here.
3. **Make the poll cheap and single-flight.** Compare the publication marker (stat) first and admit only on a change; never queue a second run; watch the publisher's folder, not the pinned copy.
4. **Remove the unbounded small lists** (promise lists, abort listeners) and respect backpressure.
5. "Never compile at the start" (same session) touches `:283-285`: today every start runs the native preparation. Not designed here.

## Open questions

- What runs in g1-m15 1105 at 66 % of a core? Its owner machine could read that session's MCP client log and count `[semio-os-mcp]` lines (`staging`, `swapped`, `could not be admitted`, `component model`). There is no such log on the hub.
- Did the large servers get a missing-model call, or does their staging still run or repeat?
- Does a poll on those machines take longer than 15 s? Then the queue grows.
- Do the large servers have a live `semio-os-mcp` child?

## Scripts

`/private/tmp/claude-501/s/790779856170/scratchpad/mcp-memory/`: `sample.py`, `samples.txt`, `seal.ts`, `alloc.ts`, `hw.ts` (footprint table), `w.ts`, `paths.ts`.

## Added by the coordinator, 03:20

- **The lead is confirmed by reading:** `restage` in `🌉️mcp/🟦️.ts` starts a whole admission at every poll (15 s) and at every file event, whether or not anything changed or the last one is done. They are chained (`componentAdmissions.then(…)`), so as soon as one takes longer than 15 s the chain grows without a limit.
- **That would explain why siblings differ:** a server that once falls behind, on a loaded machine, never catches up; it stays busy and holds what every waiting admission holds. It fits "size goes with CPU, not age" and the up and down. NOT proven: nobody has measured what one waiting admission holds.
- **The repair exists already:** `mcp-poll-admits-on-change-stage` (remote-cache-exec, 28 December 02:38): admit only when program, catalog or a model head changed, one at a time, longer pause after a refusal; the list of attempts is emptied too. `mcp-light-front-stage` builds on it.
- **The test of the guess is free:** after that stage has landed, sessions started anew must stay small and quiet in the published records (`tree` in memory.json). If a new one still grows beyond 1 GB, the guess is wrong and the server has to state its own sizes (proposal 1).
