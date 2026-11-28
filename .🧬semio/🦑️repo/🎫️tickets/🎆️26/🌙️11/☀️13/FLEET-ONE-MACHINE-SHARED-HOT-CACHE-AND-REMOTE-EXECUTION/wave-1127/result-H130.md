ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H130/stage (gate check pending (train))

# H130: deterministic owner-pool tests on top of H126

Stage (lane H130, based on the H126 stage, bases = live hashes of 11/28 15:0x). Not landed.

## Files
- owner-pool/🟦️.ts (H126 backoff plus new `OwnerPoolWaveSourceV1` port and `ownerPoolWaveSourceV1(client)`), 🧬️schema/🔣️.json, 📣️publisher/🟦️.ts, 🧯️backoff tests: unchanged from H126.
- 🏃️runner/🟨️.mjs and 🟨️.d.mts: `runOwnerPoolV1` takes `sleep` (default real timer) and `source` (default: the fleet cache); lease heartbeat uses the injected `now`. Production wiring is unchanged.
- 🧪️tests/🧫️fixtures/🕰️virtual.ts (new): virtual clock (`drive` jumps to the next timer only when nothing else can run, idle deadlock is an error), in-memory claim table, in-memory wave source with N faults, simulated child processes (line protocol, drain, kill, exit codes) on the virtual clock.
- 🧪️tests/🟦️.ts: rewritten timing tests; 🧫️fixtures/🐍️oracle.py and 🔣️.json: fixed stale oracle.

## What was load dependent, and why
1. "sizing, limits ... Python implementation": NOT load. Deterministic red on live: commit 9c8a98ec added `retainedUnrealizedMegabytes` to the hold in TS, the oracle and fixture were never updated (row 44 limit 1118/6414 vs 7532/0; row 40 target 5 vs 4, the oracle already said 5). Oracle hold fixed, two fixture rows corrected; TS, oracle and fixture now agree. (H126/H120's "reads the live host" diagnosis was wrong.)
2. "ten pullers ... ten times faster", "a puller claims a window ... linearly", the grow test: wall-clock ratios of real timers. Now `fleetOf` runs on the virtual clock (puller `now`/`sleep` were already injectable); thresholds kept, results exact.
3. "real processes ... scale with children", "children that finish ...", "a pointer read the cache does not answer ...", the two "drains busy children" tests: real bun children plus real HTTP cache plus wall-clock ratios and bounds (also fail when a peer move leaves a module missing, seen: 🔄️rotation). Now the supervisor runs with simulated children, an in-memory wave source and the virtual clock; scale ratios virtual (4 children 3.8x, 8 children 6.7x, all 160 stored), the yield-kill bound is virtual.
4. Four tests that need real OS processes (supervisor end takes children, orphan reap, presence file, kept wave) stay real but no wall-clock assertion remains: waits are conditions with a 540 s limit, the "does not wait for children" bound is half of an hour-long owner, abort timer removed, ready-based instead of fixed sleeps, test timeouts 600 s. Every test that starts a cache server or pulls many owners got an explicit 600 s timeout (the 5 s default was load dependent).

## Proof
- Baseline, live, 5 runs on idle workers (offload): only the sizing test fails (deterministic). Local (SEMIO_TEST_FILE_OFFLOAD=never) under load ~116: 5 fail (sizing, ten pullers ratio 4.7 vs 6, finish, scale, pointer).
- Stage content in a clone of the repo tree (bun, load 90-150): 10 consecutive runs of both test files, 38 pass 0 fail each.
- `repo land check` (lane H130, load ~110): debug-lines, dangling-imports passed; tests passed (owner-pool tests 34 pass 0 fail in 90 s on the coordinator; backoff 4 pass); typecheck hit the 600 s compiler timeout because my own 10x loop ran in parallel (H126's check passed it in 113 s). A second check was stopped on the coordinator's instruction (no local runs).
- NOT done: typecheck re-run and the offload run of the staged content (offload takes live files only, the stage cannot be run on a worker without placing it live). Gate check pending (train): it runs typecheck once; types risk is the test file (`OwnerPoolRunOptionsV1` typed options) and `virtual.ts`.
- Note: the new `🕰️virtual.ts` is picked up by the gate as a test file and runs 0 tests (passed).
