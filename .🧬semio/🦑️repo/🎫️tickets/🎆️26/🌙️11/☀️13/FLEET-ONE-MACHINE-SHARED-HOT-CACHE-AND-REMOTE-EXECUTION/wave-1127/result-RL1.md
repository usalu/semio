ready to land: RL1a (overlay worker transport test); the other two red files are already fixed by queued stages FX12b and SR2k.

## Dedupe
- Broker test (`native-build/🎟️admission/🧪️tests/🧯️available/🎫️broker/🟦️.ts`, 3 red): queued stage **FX12b** (RS75, after MM2a3,MM2b3) rewrites it. The root cause was a stale expectation: the grant fixture used warden `danger`, but the grant-fit law starts a fitting unit under `calm`. FX12b switches the fixture to `calm` and adds the shedding-hold test. No parallel fix was staged.
- Format-stamps test (`build/🧷️format-stamps/🧪️tests/🟦️.ts`, "the wiring st…"): queued stage **SR2k** (RS75) rewrites it. The root cause was a stale expectation: the entry-file source is multi-line, so the substring match at line 109 failed, and the restart message moved to the build command loader. SR2k whitespace-normalises the text and updates the message. No parallel fix was staged.
- Overlay test: no queued stage contained a real tree copy of it (the SN1, PS1, GS1 and CW1 hits were proof or overlay copies of the live file).

## Overlay test (RL1a)
- Live failure: `Worker capacity acknowledgement timed out` in the "pin"/"fleet" bad-result runs. This is a load-sensitive timing assertion, not a code defect.
  - The fixture ack deadline was 3000 ms, so a cold bun worker start under load 60 to 110 failed it.
  - The test deadline was 15000 ms, and the file took 14.8 s even when it passed.
- Fix (test side only; the code is right):
  - `🧪️tests/🔣️.json`: `timeout` 3000 -> 60000.
  - `🧪️tests/🟦️.ts`: both `15000` test deadlines -> `120000`.
  - No test asserts that the acknowledgement times out, so no coverage is lost.
- Stage: `/Users/ueli/semio-wave-sp/1206/RL1/a` (2 files, no `after`).

## Proofs
- Live baseline, on an idle fleet worker: 2 pass in 1.5 s. Under load the same file fails, which confirms the diagnosis.
- `repo stage test` of RL1a under proof-slot with load about 70: 2 pass, 0 fail (stage test took 1125 s, mostly the cold overlay build).
- Not independently re-proved here: FX12b and SR2k, which carry their own proofs (RS75 notes say chain and tsc proofs are not run).

## RL1b: live tsc errors (queued at the front after RL1a)
- Stage: `/Users/ueli/semio-wave-sp/1206/RL1/b` (2 files, no `after`). No queued stage fixed either error.
- `remote-execution/🖥️server/🟦️.ts` line 52 (`failurePhase`): the server and the `🚀️offload/🩺️failure` module are live, but the scheduler outcome type had no `failurePhase` and nothing produced it. Fix in `🗓️scheduler/🟦️.ts`: `RemoteExecutionOutcomeV1` gains `failurePhase?:OffloadFailurePhaseV1`, and the scheduler's "Preparing the action failed" branch now uses `schedulerPreparationFailureV1(error)`. The message text is identical, now from the shared schema prefix, and the phase is set.
- Cargo `🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts` line 99,182 (8 arguments for 3-7): a landing overwrote `🦀️cargo/🟦️.ts` with a version that lacks the retained-bridge parameter, while the custody module and the caller still use it (HEAD still had it). RL1b re-adds exactly the bridge pieces to the live file: the import, `controlled(...,bridge)`, `prepareCargoOwnersControlledV1(...,beforeRecipe,bridge)`, `preparationPlan(...,bridge)` and `admitCargoPreparationObservationV1(...,bridge)`. Nothing else in the file changes, and the newer `cargoWorkspaceClosureScopeV1` stays.
- Proof: `repo stage typecheck` of RL1b through proof-slot. Both errors are gone. Two errors remain at `🗓️scheduler/🧪️tests/🟦️.ts` (83,103) and (161,26): `Uint8Array<ArrayBufferLike>` overloads, present in live before RL1b and not caused by it. Not fixed here.
- Precheck: OK.

## RL1c: suite-membership reds (queued after RL1b, `after` SR3)
Failing assertions of B055150 against queued stages:
- Caching `unrouted` (import-gate, manifest-gate, primary), the aggregated `reader.ts` import and the `storage-compiler` Windows budget are already fixed by queued **FX18** and **SR3**.
- Build `unrouted` (implementation-drift) is fixed by **FX18**.
- Process-testing `unrouted` (capture lines, port-declaration, stdio input) is fixed by **FX18**, **SR3** and **LR2b**.
- Platforms: graph-publication, artifacts and build-nx-tool are fixed by **SR3** and **LR2b**.
- Not covered by any queued stage, so staged as RL1c (4 files, based on SR3's tree versions):
  - `storage-budget-existing-only` was declared by `🫥️existing-only/🟦️.ts` (landed in the last auto-commit) but missing from the caching suites table and the project targets. RL1c adds the suite row (300 s budget, the three platforms, no causes), the `test-storage-budget-existing-only` project target and its entry in the sorted target list.
  - The platform evidence of `process/build-checkout-snapshot` (adds `python3-command`) and `build/build-scheduler` (drops win32, adds `python3-command`) was stale.
- Proof (`repo stage test` through proof-slot, overlay of live plus RL1c): the platforms test file is 8/8 green, which includes the existing-only row and both corrected rows. The build suites test shows "declares unknown suite" gone, but the overlay carries SR3's older build table, so `build-test-rust` shows as routed with no project target and the implementation-drift routing is missing. Both are artifacts of the missing chain (FX18 and the live drift), not RL1c's rows. `repo stage chain` does not exist in this CLI, so the full chain proof is not run.
- Precheck: OK.

## RL1b rebase (live changed `🦀️cargo/🟦️.ts`)
- Live now carries the retained-bridge parameter in `🗂️workspaces/🦀️cargo/🟦️.ts` (a peer restored it, in a slightly different form on line 88). RL1b therefore no longer touches that file: its tree file, base file and `bases` entry are removed. RL1b is now the scheduler `failurePhase` fix only (1 file, base `5a619af5…` = current live hash).
- Typecheck through proof-slot after the rebase: the `server` line 52 and Cargo line 99 errors are gone. Only the two pre-existing `🗓️scheduler/🧪️tests/🟦️.ts` errors (83,103) and (161,26) remain. Queued stages LT1d, G1o, A1n, JH2b10 and HR2b4f already carry that test file, so I did not stage a competing edit.
- Precheck in landing order: RL1a, RL1b and RL1c all OK.
