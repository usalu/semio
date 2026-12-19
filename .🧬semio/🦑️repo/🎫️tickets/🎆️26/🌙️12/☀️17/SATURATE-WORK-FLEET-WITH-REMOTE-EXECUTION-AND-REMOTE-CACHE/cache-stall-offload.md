# Cache stalls: passes moved into a child process, disk freed above the reserve (2026-12-18, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `SC` = `BUILD/🌐️remote-execution/🛰️sidecar/🗄️cache`, `M` = `SC/🧒️maintenance`. Follows `cache-503-and-roster.md` (section 4, follow-ups 1 and 2). Raw data of this run: `🗑️generated/cache-stall/` (`probe-final.log`, `sample-3.txt`, `promote.log`); scripts `cache-stall-probe.sh`, `cache-stall-promote.sh`.

## 1. Passes out of the serving process

### What ran in the serving process (cache sidecar `SC/🟦️.ts`)
| Pass | Walk | Now |
|---|---|---|
| unit cache retirement (`retireLocalStaleUnitsV1` via `createUnitRetirementScheduleV1`) | `readdirSync`/`readFileSync`/`statSync` over every entry, `access`/`stat` of every recorded source (`judgeStalenessV1`), `rmSync`, reclaim of objects (the `access` + `stat` samples of `sample2`) | child job `retire-units` |
| usage remeasurement (`remeasureStaleCasUsageV1`) | `lstat` of every object of the host store | child job `remeasure-usage` |
| relief of a full volume (`relieveVolume` of the server: `relieveMachineVolumeV1` = worktree-cache-sweep, leaked-staging, wasmtime-compiled-cache, fleet-store-staging, ...) | the machine collectors; every 507 refusal starts it; the 58 s stall of 19:12Z was its worktree-cache-sweep | child job `relieve-volume` |
| fleet collect of the cache host (`cacheHostFleetCollectorsV1`: `content-store`, `content-store-unreferenced`; `collectCasV1`: scan, links, unlinks) | ran in-process because `createRealFleetCollectPickupV1` used the in-process collectors when `cacheHostCasRoot` was given | `isolatedFleetCollectorsV1` now also covers the cache host: one fresh child per request (the isolated entry already knew `cacheHostCasRoot`) |

Not moved: `server.store.collect()` (the relief after a futile retirement) and the periodic index scan stay in the process: they own the in-memory index and already yield by the clock (`⏱️slice`, async walks). A child cannot own that index; the clean follow-up is a store-level split (see 4).

### Design (schema first)
- `M/🧬️schema/🔣️.json`: jobs (`retire-units`, `remeasure-usage`, `relieve-volume`), the spec of one pass, the protocol (one JSON line per event on stdout: `report`, `beat`, `result`, `error`), the numbers (`beatMilliseconds` 1000, `stallMilliseconds` 300000, `killGraceMilliseconds` 5000), the verdict order and the texts (EN and DE).
- `M/🟦️.ts`: `runCacheMaintenanceV1(spec, {entry, environment, signal, report, beat})` spawns a fresh child of the code on disk (`liveFleetCollectEntryV1` resolves the live checkout, as the isolated collectors do), reads lines, answers the result. Progress is the beat plus every line; a child silent for `stallMilliseconds` is killed (SIGKILL, verdict `stalled`); the signal of the host sends SIGTERM and, after `killGraceMilliseconds`, SIGKILL (verdict `cancelled`). Pure `cacheMaintenanceVerdictV1` and `cacheMaintenanceStalledV1` carry the decision.
- `M/🧿️entry/🟦️.ts`: the child's main with the three jobs (`retireLocalStaleUnitsV1`, `remeasureStaleCasUsageV1`, `relieveMachineVolumeV1`), unchanged product code.
- `SC/🟦️.ts`: `maintain(spec, signal?)` is the only way the sidecar runs a pass; `retire:` of the schedule, the remeasurement and `relieveVolume:` of the server call it (the request's signal is joined with the sidecar's). `BUILD/🧺️fleet-collect/🔌️real/🟦️.ts`: `isolatedFleetCollectorsV1` takes `cacheHostCasRoot` and `home`.

### Tests (vectors + independent oracle)
- `M/🧪️tests/🔣️.json` (6 verdict cases, 4 stall cases, language-agnostic), oracle `M/🧪️tests/🐍️.py` (independent Python model of verdict and stall), `M/🧪️tests/🟦️.ts`: vectors equal oracle equal implementation; a child that blocks the CPU for 1.2 s while the host loop keeps turning (worst gap under 400 ms); failure, unknown job and silent exit reject with both languages; cancellation by signal; a child that never beats is killed at the bound; the real entry runs `remeasure-usage` and `relieve-volume` end to end. 8 pass.
- `BUILD/🧺️fleet-collect/🧒️isolated/🧪️tests/🟦️.ts`: new test that the cache host's collectors are isolated, one per class of its CAS root. 8 pass. `🧺️fleet-collect/🧪️tests` 36 pass, `⚡️caching/.../🗓️schedule` 14 pass. Through `repo test`: 15 files, 14 pass; the one failure (`🌡️host-capacity/🧹️disk-recovery/🧪️tests/🔗️run-references`, depends on open and closed tickets of the live tree) is not touched by this change. `🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` fails on a missing export (`staleDaemonDecisionV1`), another agent's half-edit.

### Delivery
Promoted twice (`SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en`; the first try hit "no promotion lock within the lock wait", the retry loop `cache-stall-promote.sh` passed on attempt 1): sealed snapshot `d1aba3e936fe`, then `5cc1c92459c1` with the relief job. The cache restarted itself by hand-over: 22:05:07Z (pid 30182, three jobs of the first cut) and 22:31:58Z (pid 83705, all four passes), old process drained, no downtime.

### Verification (22:32 to 22:51Z, 18 min, probe `GET /healthz` every 2 s, concurrent load: `repo test` of 15 test files three times in a row, the other agents' builds, load average 45 to 60 on 10 cores)
- 495 probes: 494 answered 200, 1 timed out at 5 s (22:35:08Z); 9 took 1 s or more (max 1.67 s), 33 took 0.5 s or more, mean 0.127 s.
- Stalls logged by the cache after the last hand-over: 6892 ms (22:35:14Z), 1773 ms, 1507 ms, 2083 ms; before: 30 stalls of 10 to 58 s today, probes timing out for 30 to 60 s.
- Therefore the goal "all probes 200 under 1 s" is **not met**; the synchronous passes that blocked for 10 to 58 s are gone from the process (a 5 s sample at 22:40Z shows the `access`/`stat`/`lstat` calls on pool threads only), the remaining 1 to 7 s stalls are something else in the process (suspects: the 5-minute index scan and its snapshot save, GC of a heap of over 1 GB with 1 GiB of swap in use on a machine at load 60; the 22:35:14Z stall follows the sizing tick of 22:35:07Z by 7 s). Not pinned down: the loop-lag watch only names frames with `SEMIO_STALL_PROFILE=1` for the sidecar, which needs the sidecar environment of the daemon.

## 2. Disk on g1-server

Free space on `/System/Volumes/Data` (926 GiB): 71 to 75 GiB before (reserve 74.11 GiB), 103 GiB after (margin 29 GiB). The figure also moves with the cache's own collection and the other agents' builds; the cache stopped refusing writes with 507 once above the reserve (the 22:19Z relief says "89.06 GiB free").

Deleted (no user input; each checked for holders or references first):
| What | Freed | Why it is clear |
|---|---|---|
| `~/.cache/semio/native-fallback/<digest>` x 10 (15666a041beb, 1856e37101f2, 3b2db9d07c21, 4590be49ba34, 5d9a7d8b2346, a87428bc0c56, c85f71bfa475, d7ac6982671c, ff36175984ea, afc22b4e9c88) | 6.7 GiB | per-attempt build and target directories of earlier native-fallback attempts of Dec 17 and 18, no process held them; kept: the newest `4acb60aececc`, the reusable unit store `u` and `s` |
| `~/semio-demonstrator-target` (wasm-dev, wasm-release, wasm32-wasip2) | 2.3 GiB | cargo target dirs of Sep 5 and 6, referenced by no file of the repo and no process |
| ticket `🗑️generated/play-native`: `chain-*` x 36, `logs`, `logs2`, `vite-out`, `locks` | 2.8 GiB | old chain dirs and logs; kept: the mounted case-sensitive image `m` and its backing `cs.sparseimage` (55 GiB, not touched), all `*.ts`, `*.sh`, `*.py`, `plan.*`, `pkg`, `tools` |
| ticket `🗑️generated`: `saturation` (cold-home-sat1 to 5), `offload-grant`, `lock`, `g1`, `dl`, `da` | 0.2 GiB | raw receipts and logs; the reports cite only summaries (the reports name `generated/g1/setup.txt` as the origin of one table: that raw file is gone, the table stays) |

The cache's own collection (retirement passes every minute under pressure, the 22:19Z relief) contributed the rest of the 28 GiB.

Not touched, with the reason: `Docker.raw`; `~/go` (3.7 GB, user data); `~/.Trash`; `~/.cache/semio/cas` (30 GiB, the live host store, collected by the cache itself); `.cache/b/*` (live partitions, mounted images); `/Users/Shared/semio-store` (shared fleet store, live pins); `~/.l` snapshot lanes (clones, no physical gain); the 55 GiB `cs.sparseimage` of the mounted `m`. `repo cache gc --dry-run`: 0 B (footprint logs 16 KiB, test scratch 1 MiB); `repo fleet collect g1-server --dry-run` (11 classes): the request stayed `requested` for 240 s (the worker did not pick it up in time, read it with `repo fleet collect status 6df1b9abad82`).

## 3. Files
- new: `M/🧬️schema/🔣️.json`, `M/🟦️.ts`, `M/🧿️entry/🟦️.ts`, `M/🧪️tests/🔣️.json`, `M/🧪️tests/🐍️.py`, `M/🧪️tests/🟦️.ts`; ticket scripts `cache-stall-probe.sh`, `cache-stall-promote.sh`.
- changed: `SC/🟦️.ts`, `BUILD/🧺️fleet-collect/🔌️real/🟦️.ts`, `BUILD/🧺️fleet-collect/🧒️isolated/🧪️tests/🟦️.ts`.

## 4. Follow-ups
1. Name the remaining 1 to 7 s stalls: run the cache sidecar once with `SEMIO_STALL_PROFILE=1`; then either slice the 5-minute index scan and snapshot save by the clock (`runCasSlicedV1`) or split the store so that its collection and scan run in a child that publishes the index delta.
2. `repo fleet collect` requests to g1-server stay `requested` when the cache role is busy; the pickup of the cache host now runs children, so check that the answer arrives within the wait.
3. Free space for the reserve: the cache cap is derived from the free space, so more free space also raises the cap and stops the minute-by-minute retirement; keep 25 GiB above the reserve.
