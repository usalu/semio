# Retained unit credit for in-process retries (blocker g1-m20-264)

## Finding: a sound witness exists, but only for snapshot builds

Facts read from the code, not assumed:

- The retry is `retryArtifactCompilerTempfailV1` inside `retryComponentBuildStorageV1`, called from `buildComponentClosureV1` (driver-stages). The plan, the source root and `sourceProof` are computed once outside the retried `run`, so every attempt reuses the same source root.
- A source root that is a checkout snapshot is content-addressed: `requireCheckoutSnapshotRootV1` proves `basename(root) == checkoutSnapshotIdV1(rowsDigest)`, and the rows digest covers every file's hash. That digest (`snapshotDigest`, already forwarded to the rooted driver) is the existing identity of source content. A live tree (`mode != release`, no `snapshotSources`, declared root equals repo root) has none, so it earns no credit.
- The lane is re-acquired by `withRepositoryComponentLaneV1` on every attempt; `holdLaneForRestart` asks the pool for the same lane, but nothing guarantees it. The witness therefore records the lane build directory and requires equality.
- Toolchain: `store.toolchain.digest` (content digest of the sealed rustup generation).
- Unit identity: `UnitRecordV1.key` of the broker equals `unitGraphHistoryKeyV1(unit, historyProfile)`, the key the forecast already uses. Build-script runs have no key and earn nothing.
- The unit-cache content key and the `.semio-key` producer files are NOT usable: the driver cannot compute the expected key of the current attempt before Cargo runs, and compiled units carry no content key in `UnitRecordV1`.
- On disk bytes with no record of an earlier attempt of this invocation are never credited: the ledger is an in-memory object created per `buildComponentClosureV1` call.

## Witness

`RetainedAttemptV1 = { lane, source, toolchain, units: [{ key, files: [{ path, size, modifiedNs }] }] }`.

`retainedCreditBytesV1(current, attempt, charges, observe)` credits a charged unit only if: all three context strings are non-empty and equal; its key is charged once and recorded once; it has at least one file; every file path is claimed by exactly one unit; every file is a regular file now with the recorded size and modification time. Credit per unit is `min(charge, sum of recorded sizes)`. Anything else earns 0. `mergeRetainedAttemptV1` unions attempts only under an identical context.

Floors untouched: the 2048 MiB reserve, the headroom and running-pass charges are unchanged; only `predictedBytes` of a batch is lowered, never below the part the witness proves present.

## Residual risk

- Modification time plus size is a stat witness, not a content hash; a same-size same-mtime rewrite would go unseen.
- If Cargo decides a credited unit is dirty and rebuilds it, the rewrite replaces files of equal name, so net growth is about zero, but a transient of one unit's size can exceed the lowered prediction; the reserve covers that.
- The credited bytes are counted against the earlier forecast footprint, so a unit whose real files are larger than its history charge is credited only the charge.

## Status

Done: pure functions (`retainedCreditBytesV1`, `mergeRetainedAttemptV1`, `observeRetainedFileV1`, `retainedUnitOfV1`), schema definitions, fixture `retained-credit.json` (16 credit and 6 merge cases), Python oracle laws `retained` and `merge`, test `retained-credit.test.ts` (TypeScript, Python and SQLite agree; real-file test).

Not done: the test could not be run (the repo runner exited 75 four times waiting for memory and kernel promotions while the CAD build runs) and the driver is NOT wired.

## Wiring still to do (one final edit, must type-check)

1. `buildComponentClosureV1` (driver-stages): create `const ledger: RetainedLedgerV1 = { attempt: undefined }` once, pass `retained: { ledger }` into every `run`.
2. `runRepositoryComponentRootedV1` lane callback: add `source: options.snapshotDigest` and `toolchain: store.toolchain.digest` to that option and forward it to `runNativeBuildDriverV1`; no snapshotDigest means no credit.
3. `NativeBuildDriverOptionsV1.retained?: { ledger; source; toolchain }`; context lane is `resolve(generation.build)`.
4. `componentBatchesV1`: trailing `retain?: true` adds `charges` (history key and footprint bytes of the units the batch adds) to each batch; keep `batches = planned;` (the guard test requires it and forbids `creditPresentBytesV1`).
5. Net bytes of a batch = `max(0, bytes - retainedCreditBytesV1(context, ledger.attempt, batch.charges, observeRetainedFileV1))`, evaluated again in `runPass` right before `admitPassStorageV1` (use it for `predictedBytes` and the `inflight` hold) and for the batches handed to `admitNativeBuildUpfrontV1`.
6. After `measureOutputs()` at the end of an attempt, for every broker unit with exit 0 record `retainedUnitOfV1(unit.key, dirname(unit.artifact), unitOutputNamesV1(...))` and `ledger.attempt = mergeRetainedAttemptV1(ledger.attempt, {...context, units})`; `unitOutputNamesV1` is `unitOutputBytesV1`'s filter split out in the admission module.

## Wiring

This section replaces "Not done" and "Wiring still to do" above.

The driver was already mostly wired by a concurrent edit (per-invocation ledger, `charges` on batches, netting, recording after failed attempts, `unitOutputNamesV1`). Corrected on top of it:

- Source witness is the checkout snapshot digest (`options.snapshotDigest`). It was a hash of unit-graph identities, which covers no file content. A build without a snapshot (live tree) now earns no credit.
- Toolchain witness is `store.toolchain.digest` (was `store.toolchain.root`).
- Net bytes are evaluated again in `runPass` right before `admitPassStorageV1` (`netBatch`), so a file removed after planning is charged again. A recompile replacement is netted the same way before it is compared with the held bytes.
- `warm-batch-credit.test.ts` asserts both of the above.
- Type fix in `componentBatchesV1`: the reduce seed is `measured: true as boolean`.

### Test results (`repo test-file`)

| File under `component-pass/` | Result |
| --- | --- |
| `💾️storage-gate/🧪️tests/warm-batch-credit.test.ts` | 4 pass, 0 fail |
| `💾️storage-gate/🧪️tests/🟦️.ts` | 28 pass, 2 fail |
| `💾️storage-gate/🧪️tests/availability-reconcile.test.ts` | 7 pass, 0 fail |
| `💾️storage-gate/🧪️tests/reclaim-ladder.test.ts` | 15 pass, 0 fail |
| `💾️storage-gate/🧪️tests/📐️scope.test.ts` | 2 pass, 0 fail |
| `🧪️tests/🟦️.ts` | 19 pass, 0 fail |
| `💾️storage-gate/🧪️tests/retained-credit.test.ts` | never executed |

- The 2 failures ("actual provisional owner checks original storage before physical facts", "actual provisional wait is bounded and rechecks before every recovery") look for `verifyProvisional` and `waitProvisional` in driver-stages. Neither declaration is in commit `d9a463a0f42c` or in the current file; the tests are newer than that commit.
- `retained-credit.test.ts`: first capacity (exit 75) and tooling-promotion (exit 1) failures, later "no machine has managed tool uv, managed tool python" (blocker `g1-m16-599`), although `repo tools verify uv` and `python` exit 0.

### Type check (`repo typecheck --no-importers` on the driver, driver-stages and the warm-batch test)

Failed; it counted 7 errors at four distinct places. None is on a line changed for the witness or the netting. The reduce-seed errors in `componentBatchesV1` (line 313) are fixed afterwards and not re-checked. Open: `component-pass/🟦️.ts(1228)` TS2554 (expected 2 arguments, got 3) and `driver-stages/🟦️.ts(163)` TS2322 (plan type); 204 errors in other files were not counted.
