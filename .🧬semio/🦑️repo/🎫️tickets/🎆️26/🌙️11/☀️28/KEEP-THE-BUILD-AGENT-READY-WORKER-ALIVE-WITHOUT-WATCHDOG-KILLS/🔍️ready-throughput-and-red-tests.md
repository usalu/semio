# Evidence: ready event loop throughput and the four red sidecar tests

## 1. Throughput (synchronous NFS writes on the loop)

Before (log `.cache/f/sidecars/build-agent.log`, 11:52Z to 12:25Z, lines `ready: event loop was N ms late` / `stalled for N ms`): 36 lines, 400 to 4325 ms, all in synchronous store calls:

| Culprit | Frames | Lateness seen |
|---|---|---|
| status writer `ready.json` | `write@ready:499` writeFileSync / renameSync | 0.41 to 1.83 s |
| store mirrors (log mirror, slice report, timings, memory mirror) | `readyWriteStoreFileV1` writeFileSync / renameSync | 0.41 to 1.6 s |
| metrics publication / pool read | `publish@publication:91` statSync, `readFileSync@metrics:26` | 0.5 to 4.3 s |
| partition census | `partitionCensusV1` lstatSync | 0.6 to 1.3 s (below the task list, local fs walk, left) |

Fix:

* `createReadyStoreWriterV1` (ready): `write(file,text)` returns at once; per file only the newest pending text is kept, one write per file is in flight (order kept), each write is temp file + atomic rename with the old fallback (direct write when the rename is refused), failures are swallowed as before, `flush()` ends the service orderly (bounded to 5 s).
  Used by the status writer, the memory mirror, the census mirror, the log mirror, the slice report and the timings.
* The metrics collector now runs in a worker thread (`📈️metrics/🧵️thread`), so its sync store reads and publication stall that thread only; without worker threads the old timer path runs.
* `createLoopLagWatchV1` got `summaryMilliseconds`: every 5 min the ready service says the worst lateness and the number of ticks later than 100 ms (bilingual), so a quiet loop is proven, not just unreported.

Tests: `🚦️ready/🧪️tests/🗃️store-writer` (coalescing and order, fallback and silent failure, 400 ms store without loop delay over 100 ms, status and mirror equal to the synchronous ones, last-write-wins agreement with a Python model), `📈️metrics/🧪️tests` (thread and timer path write rings and publish, loop under 100 ms), `🧪️tests` (summary line).

## 2. The red tests

| Test | Red before today? | Cause | Cure |
|---|---|---|---|
| `watchdog` (10 cases, `stallAt` +14..17 ms) | red since commit 4f7062f (today 02:18, H70 stop-sender work): it introduced `readyAdoptionClockV1` (a stage adopted without history starts its stall clock at the adoption, `stop-sender` test) but the older test still asserted the log mtime; the synchronous `ps` is not involved | test expectations of the old clock | test asserts the adoption clock (between the start and the end of the adoption, never before the start); case `foreign` now expects a restarted clock, as an untrusted record is no history |
| `priority` (python oracle) | red on every host whose `python3` has no `jsonschema` (this Mac, g1-m13), since 2026-11-22 | bare `python3` instead of the provisioned interpreter the repo hands to every test (`withProvisionedPythonV1`) | the test resolves the provisioned interpreter |
| `wave-costs` | red on every host with less memory than the 18.8 GB measuring host, since 2026-11-15 (cost ceiling of the host = memory less floor, 13312 MB on g1-m12) | test depended on the memory of the machine that runs it | `costCeilingMegabytes` on the graph read input (default the host ceiling), the test fixes it; a second test proves the lowering to a smaller ceiling |
| `tools-grace` handoff | red since 01324745 (2026-11-22, `progressCeilingMultiplier` 24): a progressing stage is no longer stopped at the hard cap, the test expected the 5 x soft stop of the tools grace budget | policy change, test not adapted | test policy sets the ceiling to the grace budget (5); `absolute-deadline` test (tools 25 x soft) unchanged |

None of the four was broken by READY-LIVE or GEN-LOCAL edits; `agent lease` in `🧪️tests/🟦️.ts` failed once on a loaded g1-m13 (30 s window) and passed locally.

Further causes found by the full run (cured): `ready` lease test used the real start time of pid 222 of the host (pid-reuse check), now injected; the new store-writer test gated the wrong rename (race between two files), now gated per file. `agent lease` and `closure` restart tests failed once each on loaded hosts (30 s / SIGTERM race inside a restart) and passed alone and in the final run; not caused by this work.

## Live numbers (build-agent.log, the ready worker)

| | Before (11:52Z to 12:25Z, 33 min) | After |
|---|---|---|
| lines `event loop was/stalled` | 36, 0.41 to 4.33 s | none from 12:25Z; summary of 12:43Z over 300 s: worst 121 ms, 2 of 299 ticks over 100 ms; of 12:48Z: worst 7 ms, 0 of 300 ticks over 100 ms |

Full sidecar run (84 files): 84 passed; typecheck of the sidecar: 0 errors.
