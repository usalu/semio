# test-file suite: two failures were stale expectations, not production regressions

Suite: `🔬️test-file/🧪️tests/🟦️.ts` (47 tests). Neither failure comes from today's `dependsOn` or `.rs` routing changes.

## 1. Provider root, Cargo preparation custody storage (revised)
- Inside a snapshot lane `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` makes `repositoryLeaseDirectoryV1` resolve to the live lease store, which the test fence refuses ("A test reached the live repository store"). A private temporary checkout is its own root, so the test now unsets the live-root variable around `providedTestEnvironmentV1` (restored afterwards) and keeps the original assertion: all three paths lie below the checkout. My earlier lane-aware expectation was wrong and is removed.

## 2. Cargo-routed floor (`testFileCargoFloorV1`) - the invariant is kept
- The nested side already uses the same function: `admitBuildCapacityV1` (`🌡️host-capacity/🟦️.ts`) reserves `minimum=cargoOrchestrationMegabytesV1(cargoOperation.fixedMegabytes, readCargoUnitsHintV1(directory, ask.lineage))` and refuses with `cargo-orchestration-grant` when the held grant is smaller. `testFileCargoFloorV1` calls the same function with the same hint, so both agree by construction; the nested cargo reserves min(1536, floor 1024)=1024 MB when no hint exists, not 1536. Nothing in production needed a change.
- The failing assertion compared the floor with the raw `cargo.fixedMegabytes` (1536), which is not what the nested cargo reserves. The test now asserts the invariant itself: the booking is at least `cargoOrchestrationMegabytesV1(cargo.fixedMegabytes, undefined)` without a hint, at least `cargoOrchestrationMegabytesV1(cargo.fixedMegabytes, 100000)` with a hint, and still above the plain test-file size and (with a large hint) above the fixed size.

## 3. Identical envelope (stale after the finite-Original design change)
- `repo test-file` now grants its child a finite Original (`testFileOriginalBudgetMs`: a declared orchestrator budget stands, else funded timeout + elapsed slack), because genuine births refuse an unbounded one (ticket GET-PUZZLE-PLUGIN-WORKING-END-TO-END, claude-testfile-budget-dec06.md). The test expected 0 (unbounded) from test-file.
- The test now expects `testFileOriginalBudgetMs(funded plain budget, slack)` (asserted finite) for the test-file path without a declared budget, the declared budget for both paths with one, and the orchestrator's own envelope (0) for the suite-runner path.

## Verdict
`repo test-file -- <suite>` (run 11, launcher 1.1.0 first on PATH): 49 pass, 0 fail, exit 0. The three "failing fixture fails on purpose" cases are the intended red fixtures run as children. Earlier runs were blocked by capacity refusals, the post-panic promotion error and another agent's transient `compileBudgetPolicyV1` edit.
