ready to land: /Users/ueli/semio-wave-sp/1204/SG1/stage

# SG1 (12/04): the "cache:storage-graph-processes remains active" stall in the tests gate

## Findings
1. There is no holder and no wait. In `[script] <cmd> remains active on <path>/bun (shared, N s)` the resource is the bun binary itself, a label for "this command uses the toolchain, shared". It is not a lock or a lease, and no lock file exists (`.cache/b/t/m/bun/<hash>/` holds only `bun` and `.toolchain.json`). The line is the generic 1 Hz heartbeat of any command longer than 15 s. The holder is the running test process (`bun test` of the closures file); `ps` showed it alive and working. No leaked lease from a dead pid. (H318's note "waited for a resource the running whole read holds" misread this line.)
2. The suite itself runs 14 min. B174648: `Ran 27 tests across 1 file. [857.94s]` for `...📏️headroom/🧾️closures/🧪️tests/🟦️.ts`. I reproduced it in an overlay through `landTestsV1`: 930.7 s wall, 163.9 s user + 86.6 s sys = 26% cpu (load ~60). So 74% of the wall time is waiting for CPU and IO. The file registers 22 isolated tests (`registerIsolatedBuildTestV1`), each a serial child `bun test` that re-imports the module graph, adopts the private repository and builds a native image fixture. A child boot alone is 7.4 s wall for ~1.5 s cpu. No spawn loop, no graph walk.
3. Four scenarios of that file fail on live, in the three batches I checked (B013550, B110101, B174648): `leaf-replaced`, `ancestor-replaced`, `reference-replaced`, `new-reference` ("Isolated build test did not end with its declared primary rejection"). Each takes 25-48 s because the production refusal is a `ConcurrentEditErrorV1` (`from: snapshot`), which the snapshot churn profile retries ("Waiting 250 ms, then restarting with a fresh snapshot (1 of 6)") while the test re-mutates on every attempt. Reproduced in the overlay (4 fails). Not fixed here: it is production churn semantics versus the test's refusal contract and needs its own lane (see the follow-up below).
4. Log noise is a defect and is fixed here. B174648 holds about 17,100 lines, of which 8,391 are `[script] {json}` rows, 5,767 sentences, and 3,203 other. `createScriptProcessProgressWriterV1` sent every generic activity row straight to stderr (the `count===null` path), once per second, in JSON plus a sentence (plus German). Measured before: 40 stderr writes in 20 s. After: 8 writes in 65 s.

## Fix (stage SG1, 5 files, all under `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/`)
- `🧬️schema/📈️progress.json`: `longActivity.heartbeatMilliseconds` 30000 and `maximumTracked` 64, plus the `LongClockCases` definition.
- `🟦️.ts`: the writer paces generic activity rows at or above the 15 s long threshold, one row per activity (owner, command, resource, mode) per heartbeat. The first row, any clock rollback or elapsed reset (which first flushes the pending row), the newest pending row at `flush()` and a non-running stage always get through. Rows below 15 s, dependency work, cache, tooling, queue, provider and stage rows are unchanged. Presentation only: every `publish`, yield, cancellation check and idle observation still runs. Wired in the real `withScriptProcessEnvelope` writer, which every command shares.
- Tests (`🧪️tests/📈️progress/🟦️.ts`, `🔣️.json`, `🥒️.feature`): 7 fixture cases (`longClockCases`) checked three ways: hand-listed expectation, per-step SQLite decision oracle, and the real extracted writer; plus a one-hour 1 Hz bound test. They fail on the old writer (2 red) and pass on the new one.

## Proof (one overlay `~/.l/3f08/boot-SG1`, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, deleted)
- Direct bun: progress test file 28 pass / 0 fail, plus graph-phase 76 pass / 0 fail in total.
- Stage-restricted tsc (the two .ts files): 0 errors (25.7 s).
- Real run through `withScriptProcessEnvelope`: live code 40 writes / 20 s; stage code 8 writes / 65 s.
- Queue precheck: SG1 OK. H445A0h (same schema and fixture json, base equal) and IM2c (same `🟦️.ts`) merge cleanly with `git merge-file` against SG1.

## Queued
`SG1 /Users/ueli/semio-wave-sp/1204/SG1/stage` at the head of `T/🧰️scripts/H403/queue.txt`, no afters (B193013 was the only in-flight batch and does not hold SG1 paths).

## Follow-up (not in this stage)
- Closures suite: make the four negative scenarios fail fast and deterministic (the refusal must not be retried by the snapshot profile, or the test must stop re-mutating on attempt 2), and run the 22 isolated children with bounded parallelism. That would cut about 4 minutes of retries immediately.
- One caveat: the overlay's `checkout-snapshot` schema import fails in two other tests of that file (`inference`, `reader remains an executable derived Source entry`). This is an overlay artifact of my clone, not seen in the gate logs.
