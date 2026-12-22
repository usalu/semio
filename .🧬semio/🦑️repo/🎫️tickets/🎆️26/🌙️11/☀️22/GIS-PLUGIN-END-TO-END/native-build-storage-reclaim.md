# Native build storage: reclaim before refusing (2026-12-21)

## Root cause
1. `nativeBuildGenerationV1` never recorded a run owner and the driver never ended a warm run (`writeRunOwnerV1` / `endRunV1` were only used by tests, whose contracts in `component-pass/run-owner/tests` therefore failed). Every warm run left ~0.5-1 GiB of stage work in `components/runs/<generation>` on the image.
2. `repo cache gc` retires those runs only after 10 min minimum age and, for ownerless runs, only after 24 h retention; it is not part of `--area=unit-cache`, so it freed 0 B.
3. `admitPassStorageV1` had `reclaim` and `reconcile` ports but the driver wired no run retirement and no growth; `retryComponentBuildStorageV1` passes `recoverBacking: async () => false`. The gate therefore refused with 465 MiB of dead runs and a growable image.

## Change
- Gate ladder (`storage-gate/index.ts`): reconcile, retire stale runs (`retire` port), cache reclaim, grow the image (`grow` port, `StorageGrowPortV1`), then refuse. The refusal (en / de) has a `{tried}` part saying what was retired and what growth did or why it was refused.
- `storage-gate/stale-runs`: pure `staleRunActionsV1` plus `retireStaleRunsV1`. Stays: non-run names, current generation, live owner, anything written within 10 min. Ended or dead runs are trimmed to report plus owner record, ownerless runs are removed. A run whose state or last write changed is skipped; cancellable.
- `component-pass`: warm generation writes its owner; `disposeDriver` ends the run unless `retainRun`; `runPass` passes `retire` and `growStorage` to the gate.
- Growth uses the existing lane image mechanism (`ensureLaneImageV1` via new `growLaneImageV1` in `placement/real`, which `growIdleShardForProjectionV1` now wraps): the lane exposes `growStorage` and `driver-stages` hands it to the driver. The mechanism itself refuses against host watermark, commitment budget, cap and live holders; the reason lands in the refusal.
- Schema: `staleRunMinimumAgeMilliseconds`, new bilingual messages.

## Tests
`storage-gate/tests/reclaim-ladder.test.ts` with `fixtures/reclaim-ladder.json` (ladder rows checked against a SQLite oracle, run-retirement rows, real temp-dir retirement). Also re-run `run-owner` tests.

## Status
Run directly with bun (repo queue was starved): `reclaim-ladder.test.ts` 15 pass, `availability-reconcile.test.ts` 7 pass, gate `tests/index.ts` 28 pass / 2 fail (the two `verifyProvisional` source-text tests of the concurrent provisional-backing work, unrelated), `run-owner` unit tests 6 pass. The run-owner `driver` and `driver-failure` tests need the issued Script invocation harness and cannot run under bare bun. Direct `tsc` of the changed files shows no error in the changed lines (remaining output is bare-config noise and pre-existing errors).
The stale-run policy was tightened concurrently: only proven ended or dead runs are trimmed to their report; ownerless runs stay.
Limits: a held home image cannot be grown in place; `components/f*` fresh generations are not retired by the gate.
