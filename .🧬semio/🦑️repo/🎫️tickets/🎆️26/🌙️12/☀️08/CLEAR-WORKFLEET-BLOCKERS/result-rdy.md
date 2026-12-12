# Lane RDY (12/11 Midday): ready sidecar suite, 16 failing files

## Cause
Not the 5 s tree poll or the drain gate. The stall tests got no stall because the stage never started: two guards that landed earlier made the fake worlds invalid.
1. Launcher gate (`readyRepoBinaryV1`): a `repo` whose `--version` does not print a launcher at least `minimumLauncher` is not a binary, so `runReadyStageV1` ended `spawnFailed` ("no repo binary below ..."). Every fake `repo` shell script was a seed in its eyes.
2. Store gate (`storeGateV1.open`, used by `createReadyStatusV1`, `readyForegroundBusyOfStoreV1`, the census mirror and the ports): answers true only after a probe ended ok, so tests on a fresh scratch store wrote nothing (ENOENT) or read nothing until the test awaited `storeGateV1.settle(store)`.
3. Live store (the one failure that named `privateRepositoryWorkspaceV1`): the tools-grace handoff test resolved machine paths through `machinePathV1` without a private workspace, so it reached the checkout's `.cache/b/l/m`.

## Done
- New shared fixture `sidecar/🚦️ready/🧪️tests/🧫️fixtures/🟦️.ts`: `currentLauncherScriptV1(script)` prefixes a fake `repo` with a `--version` answer of the declared minimum launcher. Used by stale-stage, stale-waiting, code-stop, disk-guard, stop-sender, holder-custody, stage-observers, capacity-wait, plan-offer wiring and the warden-hold fixture.
- `await storeGateV1.settle(store)` added to status-invalid, holder-custody (ready.json test), plan-producer wiring, partition-census.
- Handoff test opens `privateRepositoryWorkspaceV1()` first (no more live store reach).
- Real code bug: `readyIdentityV1` (process-tree/🟦️.ts) mapped a recorded start of 0 to "gone" since the shared identity module returns "unknown" for 0; the documented contract (pid alone counts) is restored.
- Stale test expectations aligned to the contract: external-stop (`stage-failed` keeps Ready in a refresh, uses `tooling-compiler` as the dropping code), stale-launcher (effective patterns = `readyStaleLauncherPatternsV1()`, includes `[stale-binary-contract]`), step-overdue (darwin sync start has ms precision, table has 1 s: tolerance < 1000 ms).

## Verified by
- Whole ready suite (87 files incl. new fixture, foreground, one `repo test-file`): 81 pass, 6 fail; the 6 then fixed and re-run: process-tree 16/16, partition-census 6/6, warden-hold integration 1/1, containment 16/16 (it failed once under load: spared child died; passes alone, not changed), step-overdue 22/22 (de variant timed out once under load).
- `repo typecheck --local --no-importers` on 11 touched files: passed.
- Not run as a file: `🩺️workers/🪪️enrichment` (declares tests, both skipped without `SEMIO_TEST_FLEET_READER`; the runner refuses a suite that runs none: needs its native-reader env).

## Not done
- No ready `🟦️.ts` code change, so no install needed for the contract; `process-tree/🟦️.ts` (readyIdentityV1) rides the replicated tree, the sidecar picks it up at its restart. INSTALL REQUEST (RDY): none (TS only, sidecar restart).
