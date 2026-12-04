ready to land: /Users/ueli/semio-wave-sp/1204/CL1/stage

# CL1 (12/04): storage-graph closures test, four reds and wall time

## Root cause of the four reds (leaf-replaced, ancestor-replaced, reference-replaced, new-reference)
Neither the test nor the snapshot retry layer is wrong; the isolated-test harness is.
- The production refusal of these four is a `ConcurrentEditErrorV1` (`from: snapshot`). Any other refusal of the file is a plain Error.
- The child's birth (`receiveScriptProcessInvocation`) hands every terminal failure to `handleRestartableFailureV1`. The handler installed by the format-stamps module turns an escaped concurrent edit into: print "Waiting 250 ms, then restarting with a fresh snapshot (1 of 6)" (en + de), sleep 250 ms, `process.exit(restart code)`.
- The child dies there, before its `afterAll` writes the `[isolated-primary]` record to stdout. The parent finds no record: "did not end with its declared primary rejection". Measured: child stdout holds only `[isolated-settled]`; child stderr ends in the cut-off German retry sentence.
- SG1's reading (the snapshot layer retries 6 times and the test re-mutates on every attempt) is wrong: there is no retry loop. The 25-48 s are one ordinary child (boot plus native-image fixture) at load ~55. The retry text is only the restart announcement before the exit.
- The restart exit is correct production behaviour for a command and stays. The harness now settles first: `observeIsolatedTerminalFailureV1` is passed as `observeTerminalFailure` of both `receiveScriptProcessInvocation` calls of the test birth. It records the failure and writes the primary record synchronously (`writeSync(1, ...)`, once, `publishIsolationPrimaryV1`), then the handler may exit. `afterAll` publishes through the same once-only function.

## Why each scenario needs its own process
The 12 refusal scenarios (corrupt, symlink, hardlink, leaf-replaced, ancestor-replaced, reference-replaced, new-reference, cancel, busy-reader, busy-writer, exact-task-missing, optional-new-reference) end in a rejected issued operation. That closes the shared Original of the process ("Original process admission closed - first failure: ..."), and the contract of the test is that the refusal is the primary failure of that process. They keep a child each.
The other 10 (orphan, referenced, key-reference, generation, inference, publication-fallback, pack, pack-unproven, unknown, optional-release) never reject an issued operation. They now run in the process of the file and share its one boot (`refusedScenariosV1`, `registerClosureScenarioV1` in the closures test; one list replaces the two literal copies).

## Stage CL1 (3 files)
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts` harness fix above.
- `.../🧪️testing/📥️invocation/🪟️isolation/🧪️tests/🟦️.ts` new isolated test "isolated escaped concurrent edit publishes its primary before the restart exit" (child throws `concurrentEditV1("roster", ..., "snapshot")` with the real restart handler installed). RED on the old harness (child exits, no record), GREEN on the new one (5 pass; the 6th, "never widens its authored body timeout", fails identically before and after in this overlay harness).
- `.../📏️headroom/🧾️closures/🧪️tests/🟦️.ts` scenario split above.

## Measurements (one overlay boot-CL1 at nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, load 50-60, direct `bun test` of the closures file, one process at a time)
| run | wall | result |
|---|---|---|
| before (live code) | 869 s | 21 pass, 6 fail: the 4 reds plus `inference` and `reader remains` (the two overlay artifacts SG1 named) |
| after (CL1), `inference` and `reader` excluded | 649 s | 25 pass, 0 fail, the 4 reds pass |
Like for like (before minus the 35 s `inference` child): about 834 s to 649 s, minus 22 percent. That is all that is safe for the file as it stands; it is not a fraction.

## Concurrency: tried, measured, dropped
I built bounded concurrent prefetch of the isolated children, sized by the existing `testWorkersV1("bun-test")` (grant-aware) capped at 4. Direct bun without a grant: 396 s, but 2 of 12 refusal scenarios (reference-replaced, cancel) then failed with `NativeStorageForeignMountError`: the siblings' native images mount under the same private repository parent, and its verification sees a sibling's mount as foreign. So the children are not concurrency-safe today. Removed from the stage (no unproven pool). Also: under the `test-file` grant (1 job, 1 cpu, so `testWorkersV1` plans 1 worker) it would have stayed serial in the land gate anyway.

## Follow-ups (not in this stage)
1. Per-child private repository root (so sibling native images are not foreign), then run the 12 refusal children concurrently. Needs a way for a test file to ask the grant for more than one cpu (today the `test-file` operation books 1 job, 1 cpu, per suite; the file-budget table only declares megabytes). That is where a fraction of 869 s lives: about 40 s CPU-starved wall per fixture, 6 s of it CPU.
2. Share one mounted fixture across the 10 in-process scenarios (`registerBuildTestFixtureV1`) with a reset between scenarios; each still pays a full native-image fixture (about 30 s at this load).
3. Risk of this stage: a failing in-process scenario now closes the Original for the scenarios after it (they report "admission closed - first failure: ..." naming the cause). Previously each failed alone.

## Proof
- Stage-restricted tsc (3 files, 2618 framework files in the program): 0 errors, 48 s.
- Queue precheck: `CL1 OK`. Live files equal the stage bases at queue time.
- Queued: `CL1 /Users/ueli/semio-wave-sp/1204/CL1/stage` as the first line of `queue.txt`, no afters. SG1, FO1 and LC1 were already in flight (batch B214845), so there was no head line left to follow.
- Overlay `~/.l/3f08/boot-CL1` deleted. No process left running.
