# 🧱️ Tempfail Retry Never Ran a Second Time: Root Cause

## Symptom

The playground's pdf component pass failed with `native-build.component-pass.native-build-failed-only-on-compiler-admission-tempfail`. Then it logged "running the build again in 5 s (run 1)" and failed right away with the same error.

## Evidence

The traces covered classification per run and the scope tracker's failure latch (playgrounds #20 and #21).

- Run 1 was classified correctly: a typed `RepoErrorV1` whose cause is `cargo-admission-tempfail`, so `tempfail=true`.
- Run 2 never built anything. It threw `OriginalAdmissionClosedV1`, whose cause is the run 1 failure.
- The failure had closed scopes outside the contained attempt. It was thrown through work tracked on controls that existed before the attempt, so their owner chain bypasses the contained scope:
  - the held Cargo input views (`📥️inputs` `consume`, reused through `withRepositoryCargoPassInputsV1`)
  - retained operations (`🪢️lifetime` `withRetainedOperationV1`)
  - the store's reservation work

  `track` sealed failure propagation only along the owner chain. A contained attempt therefore could not shield its caller from failures of held outer controls.

## Fix

The fix is in `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts`, in `track`:

- When work is admitted inside a live contained attempt (`containedResourceContext`) and its owner chain does not pass through that attempt, a failure of that work closes the attempt only.
- Every owner still holds the work as pending until it settles, so draining and custody are unchanged.
- The held control and the process stay open for the next run.

New test, in `🧪️tests/☣️retry-after-tracked-failure/🟦️.ts`: "a contained attempt keeps a held outer control open when its work there throws". It failed before the fix and passes after it.

Invocation suite: 117 pass. Five tests also fail on the unmodified baseline, so they predate this change:

- profiling env contract
- canonical settlement
- the cancellation listener
- two Node cleanup timers

## Cleanup

All temporary trace code is removed from `💽️recovery/🟦️.ts` and the invocation module. The recovery tests pass 12/12.

## Second Latch: Retained Operation Lifetimes (Playground #23)

With `track` fixed, run 2 started but failed at once with `Retained operation admission closed`. The cause: a retained operation lifetime (`🪢️lifetime`, used by the compiler state and compiler capacity) was opened before the attempt. Its `record` marked the whole lifetime as failed and closed it.

The fix:

- `containedResourceAttemptV1()` (process module) exposes the live contained attempt as an opaque identity.
- The lifetime remembers the attempt it was opened in. Each frame remembers the attempt of its operation.
- A failure inside a later attempt marks only that attempt's frames. The lifetime stays open, and the root settles without that failure.

New test: `🪢️lifetime/🧪️tests/🧱️contained-attempt/🟦️.ts`. It failed before the fix and passes after it.

Through `repo test-file`: lifetime 23/23, contained attempt 1/1, retry-after-tracked-failure 12/12, first-failure 4/4.

## Compiler Image Headroom and Compaction (Playground #24)

#24 waited 30 minutes, then refused: "Insufficient physical compiler initial headroom: 3.9 GiB free of the 4.0 GiB". The Rust image is at its 16 GiB maximum. 8.4 GiB of it is the build's own held lane, and host disk is at its soft watermark (23 GiB free), so the image cannot grow.

`repo cache gc` could not compact the image: `reclaim-failed: Owned capture requires its original signal`. The cause is a contract violation that predates this work.

- `♻️reset/🧪️tests/🎚️signal` forbids handing a derived adapter signal to `captureOwnedCommandV1` beside its control.
- Five calls in `♻️reset/🧰️maintenance/🟦️.ts` and one in `🔄️refresh/🟦️.ts` did exactly that.

All six now go through `repositoryImageCommandRunnerV1`, which issues the adapter signal through a narrowed Original control. The source contract now covers `🔄️refresh` too.

- The signal test is now listed in its declared suite `storage-opening-processes` in `🗂️suites/🔣️.json`. Before, it was routed to `storage-opening` and failed with `capabilities-differ`.
- Contract source test: pass. Refresh tests: 20/20.
- The runtime half of the suite needs `repo run @semio-tech/repo-lib:test-storage-opening-processes`, which was refused for graph-plan memory during this round.

These fixes take effect once the sealed tree is promoted, because repo commands run the sealed snapshot. As an immediate measure I deleted the three failed component run generations of #22–#24 (`.cache/b/r/m/components/runs/{wEQE30c,wRGsYlO,wSEEKll}`, about 145 MB of logs and reports). That brings the image to 4.1 GiB free.

## Open: Products Charge Drift in the Collector

`repositoryCacheChargeDriftsV1` (the collector's early view) still reports the Products receipt, which is the ceiling minus the held persistent State charge, as drift. So `repo cache gc` refuses the Products areas. The opening documents this receipt as legitimate.

The existing test `♻️elastic-charge` pins the reporting of a below-policy Products receipt. Settling this needs a decision: either the collector reads the journal's State charges, or that test changes. Products has 22.9 GiB free, so it does not block anything now.
