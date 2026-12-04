# 🌐️ Service Host Leak (`repo service host run`)

Scope: the per-host graph service (`tech.semio.repo.service.*`, parent 30935, evaluated loader child 34178 on the coordinator) and the captured-snapshot loader it runs under. Also the idle-exit item handed over from `slice-pool-leak.md` (section 3).

## 1. What the live process really is

| Observation (2026-12-04 02:50–04:00) | Evidence |
|---|---|
| 34178 already **ended as a service at 19:35** (memory bound) but never exited | `$TMPDIR/semio-repo/501/exit.log`: `{"pid":34178,"rssMegabytes":3572,"heapMegabytes":1778,"reason":"memory","code":75,"tag":"181eb621d425"}` at 1796322955761 |
| Its endpoint is gone (drain removed it), so no client can reach it | listening fd 3 has no path; `repo service host status` finds no service; `host-181eb621d425.log` no longer exists |
| It still holds the store collector lock since 19:06 without one heartbeat | `~/.cache/semio/cas/v1/gc.lock` = `{"pid":34178,…,"atMs":1796321174388}`, mtime Dec 3 19:06; every other collector on the host logs `"status":"locked"` (`guard-collections.jsonl`, 2178 rows) |
| It keeps working: up to **6 concurrent readers** of the lease segments, each walking every segment from byte 0 | `lsof -p 34178` every 4 s: fds 9–14 all on the same old, unchanged `cas/v1/x/15973-….jsonl` segments, rotating through all 28 segments (208 MB) in sorted order |
| Memory is allocation churn, ratcheting the allocator high-water mark | RSS 124 → 892 → 370 → 574 MB within 2 min; phys_footprint 3123 → 3384 MB in 56 min; `footprint`: 3322 MB "App-Specific Tag 1" (bmalloc/JSC heap) dirty, only 38 MB resident, the rest compressed/swapped; `phys_footprint_peak` 4523 MB |

The service-host code itself (jobs, memo, workspaces, connections, timers) is bounded: `memo` ≤ `planMemoEntries`, workspaces ≤ `maximumWorkspaces`, jobs are removed on settle, connections on close, every interval is cleared in `drainAndExit`. The growth comes from the content store (CAS) upkeep the service carries (its own `cache.tick` plus the hosted remote cache's `enforceTimer`, both `casEnforceTickV1`, plus every store write) and from the process not exiting.

## 2. Root causes

### 2.1 Unbounded concurrent store sweeps (one watermark per short-lived guard)
`🗄️cas/🚦️guard/🟦️.ts` keeps single-flight state per root in `states`, but each `createCasGuardV1` built its **own** `createCasWatermarkV1` (flight, debounce timer, `blockedUntil` per instance). Guards are short-lived: one per `casEnforceTickV1`, one per `putCasObjectSyncV1` call (default argument), one per store. With the store above its cap (46.19 GB used / 46.17 GB cap, partition 95 % full) every write's `guard.account()` → `watermark.note()` scheduled its own debounced cycle → its own lockless `collectCasV1` sweep. `guard.sweep()` and `guard.remeasure()` (a full walk of the store) had no per-root single flight either; the tick raced `remeasure` against `watermarkStallMs` and left the losing walk running, so the next tick started another.

### 2.2 Concurrent lease reads corrupt the shared cursor → endless full re-reads, lost leases
`readCasTransientsV1` (`🗄️cas/📌️pins/🟦️.ts`) shares one `LeaseStateV1` per root. Two reads in flight take the same segment cursor and both add the bytes they read, so the offset overshoots the file: the next read either resets the whole state (re-reads all 208 MB of segments, line by line with a slicer turn, allocating an 8 MB buffer, its string and the split lines per segment) or, when the segment has grown past the overshoot, **silently skips the lines in between** (lost leases → the collector may take inputs of running actions). 2.1 supplies the concurrency, the per-shard re-reads of the collector multiply it: the locked collection never progresses (no beat since 19:06) and the churn is the RSS sawtooth.

### 2.3 Settled leases kept for the life of the process
`state.settled` keeps one number per digest ever leased until the state resets. With collections that never finish (2.2) nothing compacts, so it grows with every digest leased since the start.

### 2.4 A closed service process never exits
`runHostForegroundV1` resolves the exit code; the door only sets `process.exitCode` and waits for the event loop to drain. Leftover store work (2.1/2.2, ref'd fs ops and `setImmediate` slices) keeps the loop alive, so the "memory" exit at 19:35 left a 3.4 GB process without endpoint holding the collector lock for 8+ hours, and launchd never restarted it.

### 2.5 Idle lane services never exit on busy machines (handed over by the slice-pool agent)
`runInFlightV1` in `🏛️service/🌐️host/🟨️.mjs` counted **any** capacity grant of the machine touched within 120 s as a run in flight. A fleet worker always has one, so every lane checkout's service lived for days (g1-m13/g1-m15 ~4400 min, four on g1-m14), each with a 250–400 MB evaluated child. Grant rows carried a `pid` but no checkout.

### 2.6 Loader: source-trace set grows with every distinct file read
The captured-snapshot loader (`📥️source/🔏️closure/🍞️bun/🟦️.ts`) records every captured or live read (`p`, `r`, `x` lines) in `sourceTraceSeenV1` even when the trace is never enabled (the buffer was capped at 65 536, the set was not), and kept recording after a failed sink. In a long-lived service every new temp, pin or spill path is one more entry. The other per-invocation structures are fixed costs, not growth: `encoded` (≤ 96 MB, held by the lazy decode and the refusal catalog), `images`/`resolutions` (≤ 64 MB of sources) and one shared transpiler per module kind.

## 3. Changes

| File | Change |
|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🔔️watermark/🟦️.ts` | New `CasWatermarkSlotV1` / `createCasWatermarkSlotV1`: all single-flight state (flight, scheduled cycle, periodic tick, measurement, `blockedUntil`) lives in a slot; `createCasWatermarkV1({…,slot})` shares it. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🚦️guard/🟦️.ts` | Per-root state holds the watermark slot (`state.watermark`), the sweep in flight (`state.sweep`) and one walk of the store (`state.measuring`, shared by `measureStore` and `remeasure`): every guard of one root joins them instead of starting its own. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📌️pins/🟦️.ts` | `readCasTransientsV1` serialises reads per root (`leaseReads` tail, deleted when idle); settled digests older than `2 × transientLeaseMs` past the horizon are forgotten (the same window compaction keeps). |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs` (+ `🟨️.d.mts`) | `armServiceExitV1(code,{graceMilliseconds,run})`; `runHostForegroundV1({…,exit})` arms it the moment the service closed (also when it adopted a running one). The timer is unref'd: a clean teardown exits at once, leftover work at most the grace later. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json` | `HostPolicy.exitGraceMilliseconds: 60000`. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🌐️host/🟦️.ts` | The production service passes `exit:{graceMilliseconds:HOST_POLICY_V1.exitGraceMilliseconds}`. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.mjs` (+ `🟨️.d.mts`) | `runInFlightV1(root,{directory,at})` exported; counts only live grants whose `checkout` is the service's root or inside it; the idle timer passes `options.access?.root ?? process.cwd()`. |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` | `Grant.checkout` (absolute working directory of the holder); `Protocol.grantFormat` 2 → 3 (the grant definition changed). |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts` | `HostGrantV1.checkout?`. |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` | Both grant writers record `checkout:process.cwd()`. |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json`, `…/🪤️foreign-row/🟦️.ts` | Format 3 fingerprint recorded; fixture rows moved to "current" 3 / "newer" 4. |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/{🎚️elastic-reservation,🧾️blockers,🚪️gate,🔼️upgrade/👥️agents}/🟦️.ts` | Sidecars written with `Protocol.grantFormat` from the schema instead of a literal 2. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts` | New `createSourceTraceV1(relative,limit,append)` embedded into the loader (like the other `…V1.toString()` helpers): before a sink opens at most `limit` lines are kept and remembered, a failed sink remembers nothing, an enabled sink still writes each line once. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧬️schema/🔣️.json` | `Policy.traceLines: 65536`. |

## 4. Tests (test-driven: each new bound test failed before its fix)

| Test | Proves | Oracle |
|---|---|---|
| `🗄️cas/📌️pins/🧪️leases/🟦️.ts` "concurrent reads of one root never skip lines…" | two reads in flight then growth: the result equals the independent model on every line (failed before: 39 leases differed) | Python `🐍️.py` lease model (language-agnostic) |
| same file, "the settled digests stay bounded…" | 500 settled digests are forgotten past the retention, live leases kept | |
| `🗄️cas/🚦️guard/🧪️tests/🟦️.ts` "every guard of one root shares one watermark cycle…" | 1000 guards (one per sync put) → one cycle (`tick()` identical promise), 1000 writes schedule one cycle | |
| same file, "one sweep and one walk of the store at a time per root…" | concurrent sweeps join; 3 remeasures + 5 overlapping ticks whose walk outlives the stall bound → exactly 1 walk, never 2 in flight | |
| `🏡️resident/🧪️tests/⏲️service-exit/🟦️.ts` | a child process with a lingering interval exits with 75 after the grace; with nothing left it exits at once (timer never holds it); grace within 30–120 s | real child processes (exit status) |
| `🏡️resident/🧪️tests/🏃️run-in-flight/🟦️.ts` | own checkout / folder inside keeps the service; other lanes, a common-prefix sibling, grants without checkout, stale grants and a missing directory do not | |
| `📥️source/🔏️closure/🧪️tests/🔭️trace/🟦️.ts` new case + existing end-to-end cases | 1 000 000 distinct reads keep 1000 lines; failed sink keeps 0; enabled sink writes each line once; the real loader still writes the exact trace and esbuild agrees on the module set | esbuild (third-party) |

Commands (foreground, `bun test ./<file>`):

- `🗄️cas` suite (17 files, 180 tests): 177 pass; 2 fail, both independent of this change: `🧊️volume` real hdiutil volume (5 s timeout) and `🔔️watermark` "a lock of a live holder that made no progress for the stale bound, are taken over" (fails identically on the untouched baseline: `acquire` never takes over a live holder, see 5).
- leases 5/5, guard 6/6, watermark 11/12 (the baseline lock case), trace 4/4, service-exit 3/3, run-in-flight 3/3, foreign-row + grant-record 9/9.
- Dependents of the guard/pins (16 files): failures are environment-bound (the real partition is 95 % full so blob bounds / 507 admission tests see `partition-high`; missing `SEMIO_TEST_PYTHON_BINARY`; uploader tests) and touch no changed path.
- Closure suite: failures are harness-only ("Build test receiver admission closed", "Original parent Script process invocation required": must run under the repo test runner) and the pre-existing kernel-size headroom; every loader-running case that runs standalone (trace, warm, stream) passes.
- `tsc` (repo tsconfig, types bun) on the changed files: no error in any changed file (errors listed are pre-existing in transitively imported modules).
- host-capacity suite: see section 6.

## 5. Open

- **Restart needed**: 34178/30935 run the old captured implementation; the fixes apply when launchd starts a new service. It still holds `cas/v1/gc.lock`; killing 34178 (dead holder → lock is taken over) is for the coordinator to decide (not done here, as instructed).
- A live lock holder that makes no progress is never taken over (`acquire` in `🗄️cas/🧹️collector/🟦️.ts` judges liveness only), contrary to the watermark test's expectation; with 2.1–2.4 fixed the lock is released, but the policy decision (`lockStaleMs` takeover of live holders) belongs to the CAS owner.
- The hosted remote cache's `enforceTimer` and the service's own `cache.tick` both run `casEnforceTickV1` for the same root; they now join the same per-root flights, the duplicate ticker could be removed by the cache owner.
- A full re-read of the lease segments still happens once after compaction rewrites a segment (bounded, once per collection).
- `Grant.checkout` is the holder's working directory; a run started from outside its checkout is not counted for that checkout's service (it is then idle-bound like any other).
- The service also keeps running when its endpoint file disappears while it is alive (only the descriptor is restored); with 2.4 a closed service now always ends.

## 6. Host-capacity suite after the format bump

Full suite (78 files, 524 tests) after the bump: 505 pass, 13 fail. Four of them came from tests that wrote a hard-coded `{"format":2}` sidecar (now an "older" foreign row): `🧪️tests/🎚️elastic-reservation`, `🧪️tests/🧾️blockers`, `🧪️tests/🚪️gate` (2 rows) and `🧪️tests/🔼️upgrade/👥️agents` now write `Protocol.grantFormat` from the schema, and all four pass, so no test is tied to a format number any more. Rerun of those files with `🧾️grant-record` and `🪤️foreign-row`: 66 pass. `🧾️grant-record` is timing-bound (stats sidecar after 8 heartbeats; 4/4 then 3/4 at load average 70, the row itself validates as `Grant` with `checkout`). The remaining failures were already present before this change and are timing- or environment-bound (load average ~70, quiet growth pause 712 ms > 400 ms, image-cap sweep timing, `SEMIO_TEST_PYTHON_BINARY` missing for the Python model, wait-marker and sample-file timing).

## 7. Over-cap PUT admitted (`🌐️remote-cache/🖥️server/🧪️tests/🚧️admission`, 200 instead of 507)

**Not caused by the shared watermark/sweep.** `service-host/admission-repro.ts` (the test's setup against the guard alone, no cache store) admitted the over-cap PUT with the working tree *and* with the committed `🚦️guard` + `🔔️watermark` (loaded through a Bun resolve plugin, 5/5 admitted). `🗂️classes/🟦️.ts` is a new file of another agent and nothing in the guard path imports it.

**Cause (a census/pin race, pre-existing).** Instrumenting `casAdmitVerdictV1` / `casEvictableBytesV1` (load-time rewrite, tree untouched) showed: the first pass finds no census and starts the collection; the collection started during the five setup writes writes its census with `atMs` of its scan start, ~10 ms **before** the test pins the five objects, so it counts them as `unreferenced` (4 MiB). The second pass trusts that census: `evictableBytes 4194304 ≥ need` → `admit-evict` → 200. Whether the census lands before or after the pin is timing, so the test passed at 04:05 and fails under load. Real effect: an over-cap write is admitted against room that pinned objects hold.

**Fix.** `casPinnedBytesSinceV1(root,policy,sinceMs,known,nowMs,limit)` (`🗄️cas/📌️pins/🟦️.ts`): the bytes of stored objects named by live pins of holders the census did not know, written at or after the census. The guard subtracts them from what the census offers (`offered - pinnedSince`, counted only when the census offers anything, stopping at the offer). Renewals of holders the census already listed cost nothing, so the busy-host incident path (admit while 38 GiB nobody references are collected) is unchanged; a plain "any reference changed since the census" rule was tried and dropped because lease segments and held pins are rewritten every second on the coordinator and would have disabled that path.

| File | Change |
|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📌️pins/🟦️.ts` | `casPinnedBytesSinceV1` (+ `stat` import). |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🚦️guard/🟦️.ts` | Admission evictable bytes = census offer minus `casPinnedBytesSinceV1`. |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🚦️guard/🧪️tests/🟦️.ts` | Test "an over-cap write with refuseOverCap is refused while a shared sweep is in flight when a holder pinned, after the census, the objects the census counted as unreferenced…": real 5 × 1 MiB objects, census says unreferenced, a late holder pins them → `CasCapRefusalV1` while a sweep of another guard of the root is in flight; the same store without the pin → `collect-background`. Fails with the subtraction disabled (load-time rewrite), passes with it. |

Results (foreground): guard 7/7; guard + watermark + pins + leases + budget + admission: 36 pass, 1 fail (the pre-existing watermark lock-takeover case, section 5); `🚧️admission` 20/20 repeated runs (one unexplained failure in 43 runs before the fix's final form, not reproduced since); the direct repro now refuses 6/6 (before: admitted almost every run).

Open: a transient **lease** written after the census on an object the census counted as unreferenced is not subtracted (leases mostly protect inputs uploaded after the census, which no census counts); covering it needs the lease rows with their write time.
