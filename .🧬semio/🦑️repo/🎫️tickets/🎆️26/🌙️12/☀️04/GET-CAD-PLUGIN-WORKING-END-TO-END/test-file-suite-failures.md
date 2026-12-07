# test-file suite: two failures were stale expectations, not production regressions

Suite: `🔬️test-file/🧪️tests/🟦️.ts` (47 tests). Neither failure comes from today's `dependsOn` or `.rs` routing changes.

## 1. Provider root, Cargo preparation custody storage
- Cause: the machine-state change (`machineSharedRootV1`, `.cache/b/l`) resolves the lease store from the live root when `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` is set (inside a snapshot lane). `repositoryLeaseDirectoryV1(checkout)` therefore lies in the live root, not the temporary checkout. This is intended (lanes are link farms; nested commands share one lease store).
- The test asserted `leaseDirectory` below the checkout. Fixed to expect the root `machineSharedRootV1(checkout, shared.prefixes[0])` for the lease directory (the checkout outside a lane, the live root inside) and the checkout for `directory` and `program`. The schema and containment checks are unchanged.

## 2. Cargo-routed floor (`testFileCargoFloorV1`) - the invariant is kept
- The nested side already uses the same function: `admitBuildCapacityV1` (`🌡️host-capacity/🟦️.ts`) reserves `minimum=cargoOrchestrationMegabytesV1(cargoOperation.fixedMegabytes, readCargoUnitsHintV1(directory, ask.lineage))` and refuses with `cargo-orchestration-grant` when the held grant is smaller. `testFileCargoFloorV1` calls the same function with the same hint, so both agree by construction; the nested cargo reserves min(1536, floor 1024)=1024 MB when no hint exists, not 1536. Nothing in production needed a change.
- The failing assertion compared the floor with the raw `cargo.fixedMegabytes` (1536), which is not what the nested cargo reserves. The test now asserts the invariant itself: the booking is at least `cargoOrchestrationMegabytesV1(cargo.fixedMegabytes, undefined)` without a hint, at least `cargoOrchestrationMegabytesV1(cargo.fixedMegabytes, 100000)` with a hint, and still above the plain test-file size and (with a large hint) above the fixed size.
