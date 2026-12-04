ready to land: /Users/ueli/semio-wave-sp/1204/LS1/stage (queue line `LS1 <stage> LP1b`, head of the queue; N2b and G1 now also wait for LS1)

# LS1 (1204): a runner whose process is alive is never lost for being silent

## Cause (SC1)
At load 60-90 the runner's event loop stays silent past `heartbeatTimeoutMs` (90 s) while it lives; `decideTickV1` declared it lost and the gate's cargo run died (about 40 min per occurrence).

## Stage (6 files changed, 2 new, 2 tests adapted; the minimal part of N2 + G1, same names)
- Scheduler core: `SchedulerOwnerStateV1`, `ownerOf` on the host and the N2 `decideOwnerV1` tick (a gone owner is lost after the 5 s dead-owner grace, a queued owner never), plus `liveSilenceBoundMsV1` (new, pure): a verified-alive owner keeps its job for `90 s + 2 x 90 s x ceil(load per core)`, at most `liveSilenceMs` (900 s, G1's name and value); no load reading means the full 900 s. Host port `loadPerCore` (1-minute load / cores, undefined on Windows).
- Store: N2's `schedulerOwnerStateV1` (pid gone / reused start / queued / alive) wired into the store, `defaultSchedulerHostV1` reads the load.
- Queue: N2's `lockQueuedPidsV1`. Schema: `liveSilenceMs` (policy const, required list, property). Liveness module: N2's `decideOwnerV1` files copied byte-identical.
- Law test `scheduler/tests/silent-alive` (4 tests) with an independent Python model (`python3 -I`): 600 generated cases of the lost verdict and the bound; alive + silent 300 s at load 4.5/core is not lost, gone is lost at exactly the 5 s grace (not at 4999 ms), the bound grows with load and is capped; a real child process reads alive, is SIGKILLed, then reads gone.
- Two existing pause tests (`handover`, `identity`) model a runner silent past a tiny timeout with a fake or own pid; they now also set `liveSilenceMs` to that timeout (and `ownerOf` alive in handover), because a live runner is no longer lost at the heartbeat timeout.

## Chain (G1 is a clean superset on top of LS1)
- LS1's core, store, queue, schema trees are the base of G1 for the same four paths (`bases` = sha of LS1's file, blob added). G1's trees for core, store and schema were 3-way re-merged (hand-resolved: host type keeps `loadPerCore` and `endedBy`, G1 lost-reason functions plus `liveSilenceBoundMsV1`, G1's silence line replaced by LS1's load-scaled one, store imports both). G1 queue tree is N2's file (as before).
- N2b: its core tree now is LS1's core (N2's core plus the bound; N2b's store and queue hunks are identical to LS1's, so they rebase clean), and its two liveness files carry base = their sha (they are byte-identical to LS1's, so they drop out instead of refusing as `exists`).
- Simulated landing order LS1 -> N2b -> G1 -> A1 -> SC1 with `git merge-file` on the four paths: every step rc 0. H445A0d (schema) merges clean on LS1's schema.
- Queue: `LS1` first; `after` columns of G1 and N2b gained `LS1`.

## Proof (one overlay of the stage on live, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, one process at a time; deleted)
- silent-alive 4 pass; scheduler main 🟦️.ts + heartbeat + completion + lock-queue + pause (handover 2, identity 1, rest) + single-flight + submission + lock-contention + shared-priority + native-status + learn + running-budget green; one soak/learn timing test failed once under load 45 and passed on rerun.
- tsc over the staged core, store, queue, liveness and the new test: no diagnostics in them (the remaining errors are live noise and unchanged lines of handover/identity tests).
- Syntax of the merged G1 core and store checked with `bun build --no-bundle`; G1's own tests were not rerun (they run when G1 lands).

## Not done
- Rust twin of the tick still has no owner/silence bound (as in N2/G1).
- Not reproduced end to end at load 90.
