# Resident reds: classification

Read-only investigation, 23 December. Nothing was run, so every verdict rests on logs, source and git history.

`R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident`, `B` = its parent `🏗️build`, `pool` = `R/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`.

## 1. Product faults

### P1. A plain `run` is never coalesced
- Cause: `buildInvocationGraphSelectionV1` returns `{kind:"closure",roots}` for a plain `run` (`B/🕸️graph/🚪️admission/🟦️.ts:358-367`, since 53df9fd9c7c, 15 Dec). `B/🕸️graph/🚪️admission/🧺️coalesce/🟦️.ts:6,16` and `pool:476` (the gather window) still handle only `kind==="tasks"`.
- Fix: coalesce `closure` with `closure` (union of roots, never mixed with `tasks`), "covers" = subset of roots, and gather for `closure` too.
- Check as well, same single-kind test: `B/🧭️invocation/🕸️graph/🟦️.ts:16`, `B/🕸️graph/📥️load/🟦️.ts:609,672`.
- Covers: 7893501b (all 3 cases: four lanes, lane asking after the worker started, merged read that fails); 41a35690 "a larger selected graph rebooks capacity before its worker starts" (120 s hang, asks [3450,5750]).

### P2. The runtime cache has no bound (111781be)
- Cause: `R/🏛️service/🌐️host/🧹️retention/🪣️runtime/🟨️.mjs:7` spreads `HOST_POLICY_V1.runtimeCache`, which `R/🧬️schema/🔣️.json` (HostPolicy, about line 1924) does not have. `enforceRuntimeCacheV1` (line 36) has no caller.
- The intended wiring is described in `🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/art18-runtime-cache.md` and is absent.
- Fix: add `HostPolicy.runtimeCache` to the schema (2500 basis points, reserve 64 MiB, keep newest 8 per directory, in use 120000 ms, directory pattern for `plans-*` and `seals-*`, en and de description); call the enforcement before the write in the host `spill()` (service `🟨️.mjs` about 291-298) and in the seal store `write()` (`R/🔏️plan-seal/🟨️.mjs` about 47); restore the `disk-full-runtime` diagnosis (`runtimeDirectory` option in `R/🏛️service/🧯️failure/🟨️.mjs`, texts in the schema).
- Cases: "the declared policy is the schema's and bounds the cache to a quarter of the volume", "a write evicts the oldest entries...". The ENOSPC case is skipped on macOS and is unmet too.

### P3. The client looks for a starting service in the wrong directory (found by inspection, no listed hash)
- `R/🚪️client/🛰️plan/🟨️.mjs:232` calls `startingServiceV1(runtime.directory,…)`. Start rows are written to `runtime.exits`, and all other readers use `runtime.exits` (the two differ since 2dab52f8517). Effect: a starting service is not found and a second one can be started.
- Fix: pass `runtime.exits`.

## 2. Outdated tests (or faulty tests)

| Hash | Case | What changed | New expectation |
|---|---|---|---|
| c3ebf314 (one case) | phase counters a worker reports | heartbeat gained `workerPid` (a4148354808) | `{phase,done,total,workerPid:expect.any(Number)}` |
| 81cdc4b5, 53cf8688 | cut-stops:101, restart:52 | typed refusals (2dab52f8517) | `error.key==="build.resident.slice-worker-exited-with-code"`, value code "1". Side note: the non-restartable path seems to reach the client as `internal` with the raw `failed build.… {json}` text (not localized); worth a check |
| 974f3eb8 | 3 cases | product imports `repositoryCacheStorePartitionRootV1` and `withImageDegradedDirectLaneV1` (f7277870b18, 46fe439d90a); the test evaluates functions with `new Function` and a hand-made name list (lines 107-160) | inject both names; the product is not missing anything |
| 41a35690 | booking:113 and :326 (expect 4464, get 2048) | `sliceUnmeasuredBookingV1` replaced "max of prior and share" (53df9fd9c7c), with its own fixture row | 2048. This reverses the earlier "356 projects" decision: owner may want to confirm |
| 4b7c869b | cancelled worker keeps its tree peak | `!entry.cancelled`: cancelled runs are never learned (a849835cc0c) | `[]`; agrees with history case "a load never learns from a cancelled run" |
| 885ad026 | booking:140 | `run` selection is now `closure` (53df9fd9c7c) | `"closure"`; see P1 |
| 5bb3515c | supersession-drain | fixture lost `stamps` and `heartbeatMilliseconds` (added 2dab52f8517, gone in 95907161be5, looks like a replica overwrite) | restore the rows from 2dab52f8517; product is fine |
| fa70f7f3 | restart-cause:118-140, two 15 s timeouts | the pool waits for a missing import (`import-waiting`, up to 60 s quiet; c7d39e7de94) before `restarted-cause` | repair on `import-waiting` or inject a short `quietPolicy`. Caveat: the test file is newer than that code, so confirm with a run |
| a4ed6335 | both reload cases | since 95907161be5 `drainCutDueV1` (service `🟨️.mjs:82`) never cuts a reload that has consumers; before, it cut after `drainStallMilliseconds` | plan is not cut; only `drain-stuck` is logged. Deliberate (own test `🚰️drain-consumers`), but a truly stuck plan now holds a reload for ever, and the comment above `const reload=` still promises the stall cut: fix that comment |
| 183acf74 | identity isolation:10 | signing policy got its `identifiers` (a4148354808); test and fixture row "incomplete-policy" assume they are missing | expect the requirement with `tech.semio.repo`; rename or drop the row. Later rows not verified |
| 8775569f | native fallback:14 | catalog `service` gained `resident::run_stop` (uncommitted change; implemented in `R/🚪️client/🦀️.rs` tree) | add it to fixture `handlers` |
| ba7bc9eb | 3 service-capacity cases | the grant coordinator starts in state `full` and rebuilds only after it has served (53df9fd9c7c); the service calls `startServiceCapacityV1` at start (service `🟨️.mjs:667`) | call `startServiceCapacityV1(capacity)` first; expect `serve, rebuild…, plan, serve`; reset the event list before the cancel case. Without the start no rebuild happens, the fake planner runs and `ready` never resolves (the 120 s hang). The rebuild step still exists in the product |
| 5fa49d19 | generation-handover:104 | `finally{db.close();}` in a test that declares no `db` (it lives in another test) | remove the outer try/finally; "db is not defined" is a test bug |

## 3. Environment

The runs used `sandbox-exec` with `box.sb`, which denies writes to `<checkout>/.cache/f` (host log and exit rows), `~/.l/3f08/s` and `~/Library/Application Support/semio`.

| Hash | Evidence |
|---|---|
| 097dbff4 | EPERM on `.cache/f/host-log` (log lines 11, 72) |
| 3bd854ef | EPERM (log line 35): wedged restart, stall every time |
| b1173b87 | writing `runtime.log` in the spawn path fails and is caught; the stall-phase patch also reports boot-phase 3/0 |
| c3ebf314 (other cases) | three "no confirmed process" timeouts (pid null: detached start cannot open its log) and "second service adopts" (exit row not writable). Also: the test does not set `SEMIO_SERVICE_LAUNCHD:"off"`, so on macOS under `~/Documents` it would use real launchd jobs; add it |
| ecae4b33 | socket path 103 > 96 bytes because `TMPDIR` was a long `.cache/scratch/...` path; test should use `/tmp` |
| ba9bda00 | `Executable not found in $PATH: "bun"`: the test itself passes `"bun"` as the pool command (`poolFor`); PATH, or use `process.execPath` in the test |

## 4. Open

| Hash | State | What would settle it |
|---|---|---|
| 1f53e39e | 10 s hang. Test expects the sole slot held while capacity is reserved (active 1, queued 1); `pool` reserves first and counts `active` afterwards (both from c7d39e7de94; earlier the slot was taken at admission). Leaning product fault: several loads can reserve beyond `maximum` | owner decides whether a slot is held during reservation |
| 66851131 | run-alone slot leak, 30 s hang; some `await` (run, waiting or `pool.close`) never settles | one traced run |
| ac697553 | 3 cases hang or get minimum 2048 < 3019. Likely: after the cuts `goAlone()` lets the worker run above the broker grant up to the alone ceiling, so the fake worker is never stopped and no retry floor applies | trace decisions and asks of one run; then decide whether run-alone may exceed an ungivable grant |
| 41a35690 "a growth that the gate cannot answer" | third ask 2048, expects ≥4375: the lapsed growth records no `peakSeen`, so the next booking is the halved cut booking | owner: should the measured need be remembered here |
| 13e1636d | retried slice asks 2327 (its measured floor) instead of >3600, `disableGrowth` set: the retry booking is halved (`fitCut`). d9a463a0f42 only added `coldCut` to that rule, so it is probably not the whole explanation | trace `level`, `fitCut`, `carried` in one run; compare against 2dab52f8517, where the test last changed |

## 5. Already repaired (checked by symbols and dates only, not run)

| Hash | Evidence |
|---|---|
| 8297e245 | `R/🧾️exit-log/🟨️.mjs` now joins the directory inside `try` (patch `exit-log-optional`) |
| 96ffde7c, 1d48f5b5, c73b75bb, 363438f8 | `HOST_SEAL_ENVIRONMENT_V1`, `hostSealOfEnvironmentV1`, `directSnapshotPinEnvironmentV1`, `bootPhaseLabelV1` are live |
| f385415b, 6fc96636 | tests rewritten; the old imports (`withoutHostRequesterV1`, `processExistsV1`) are gone |
