# Capacity test failures: not caused by the lane change

Date: 2026-12-22. Pinned Bun 1.4.2, one bun process at a time.

## Verdict
The lane change (`renewLaneHoldV1`, `planWaitingRunHoldsV1`, `holdLanesForWaitingRunV1`, `relieveUnitCacheRootV1`, relief closures) did not cause the two failures.

## Evidence
- The two tests (`physicalRecoveryLaw` phases 1 and 2) call `recoverCompactCompilerHeadroomV1` through `withCompilerWorkspaceLifetimeV1` with no `relieve`. `relieveUnitCacheRootV1` and the lane pool are not on that path.
- Baseline: the child test run directly (`SEMIO_ISOLATED_BUILD_TEST=<name> bun test --preload <plugin>`) with the HEAD `recovery/🟦️.ts` swapped in through a Bun `onLoad` plugin (plugin and HEAD copy under `🗑️generated/capacity-baseline/`, removed afterwards) fails identically: assertions pass, `[isolated-settled]` is printed, then `rmSync(parent)` throws `EBUSY`.
- Cause: the settled branch of `physicalRecoveryLaw` removes `parent`, which holds the mounted image (`parent/i/m`, seen in `mount`). A mount point cannot be removed, so the body rejects with `EBUSY`. The isolated harness then sees that `EBUSY` as the primary rejection, not the declared "Resource lease timed out" / "physical compiler lock remains held", and reports "did not end with its declared primary rejection".
- History: commit 95907161be5b (2026-12-17, before the lane change) removed `detachDiskImagesUnderV1(parent)` from this settled branch and deleted the helper without a replacement. The sibling test (phase 2 of the headroom law, line 55) already tolerates `EBUSY` there because the harness teardown (`retireIsolatedTestImagesV1`) detaches the images and reports a finding if that fails.
- Other concurrent edits (recovery rewrite with sealed-module reclaim, writer `mode`, leases) were not the cause: the HEAD recovery fails the same way.

## Environment
The Rust guest build holds live compiler locks and the machine is loaded (load about 13). That did not cause these failures: they reproduce deterministically and fail at `rmSync`, not on a timeout. The earlier 306 s run's slowness is the environment.

## Change
`capacity/🧪️tests/🟦️.ts`, settled branch of `physicalRecoveryLaw`: `rmSync(parent,...)` now ignores only `EBUSY` (same contract as the sibling law). All post-conditions asserted before `checkpoint()` are unchanged, and the harness teardown still fails the test when an image cannot be retired. No assertion weakened.

## Results (after the change)
- `capacity/tests/🟦️.ts`: 15 pass, 0 fail (190 s).
- `pool/tests/⏳️waiting-run/🟦️.ts`: 2 pass.
- `pool/tests/⏳️restart-hold/🟦️.ts`: 8 pass.
- `capacity/tests/⏳️declared-wait/🟦️.ts`: 16 pass.
- No `build-contract` mounts left. My direct baseline runs leaked three images; I detached those (my own).
