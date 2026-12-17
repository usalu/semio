# Cache gc readiness, repo-tool tests and doctor unmap cap (2026-12-14)

## 1. Why `repo cache gc` exits 1 (compiler-helpers)

- The gc body runs inside the diagnostics cache-store frame (`withRepositoryCommandDiagnosticsV1`). The repair after gc (`verifyToolsAfterGcV1` -> `runToolchainsSetupV1` -> `prepareRepositoryCargoHelpersV1`) runs its optional helper step through `runOwnedToolStepV1`, which wraps it in `withContainedScriptInvocationV1`. That creates an alias invocation; inside a store frame a store may only be opened again by the exact invocation of the frame, so the compiler store open refuses with "Exact nested cache store invocation required". The repair therefore never builds the scheduler/wrapper, never writes `cargo/home/.semio-ready`, and gc stays "incomplete after the repair". The same applies to a standalone `repo tools setup all`, which uses the same diagnostics wrapper.
- `.semio-ready` is a directory of cargo-fetch readiness receipts written by `withRepositoryCargoInputsV1`; it is recreated by the first cargo prepare after the image or cargo home was recreated or collected (the live `cargo/home` has `bin`, `.global-cache`, `registry`, but no receipts). Only the nesting bug prevented the recreate.
- Fix: `outsideRepositoryCacheStoreFramesV1` (store module) runs a body outside every consumer frame; `runOwnedToolStepV1` runs the whole helper step through it. Test added to the store tests (contained invocation is refused inside a frame, accepted outside).

## 2. Repo-tool test suites

- The relocation and aside re-layout of lanes was replaced by `planHomeLanesV1` (eviction/sharding): `relocateIdleHomeLanesV1`, `reclaimUnitStorageV1`, `laneLearnedBytesV1`/`requireLaneFitV1` no longer exist. Removed the dead callers (`placement/real`) and the tests of the removed behaviour; the relayout-leftover collector is now wired into `collectRustImageV1` (it was dead) and its test drives it through that path.
- The placement pure functions (`laneAsideActionV1`, `laneRelocationPickV1`, `laneHomeShortV1`, ...) are now dead outside their own tests: follow-up candidate for removal.

## 3. Doctor: image above the unmap cap

- Fact `capBytes` (`PartitionFacts`, from `elastic::image_cap_bytes`, one source with the elastic rule), finding `storage.image-above-cap` (warn, en/de), repair `storage-image-cap` (policy, rule fix, `repair_cap`), module `💾️storage/📏️cap` (plan, carry of the ledger-carried paths into the stash, whole retirement through the orphan reclaim, only while neither a lease nor an open file holds the image). Tests: `📏️cap/🧪️tests`, fixture case and oracle entry "a mounted image above the unmap cap of its platform is a warning". The repair was NOT run.

## Environment blockers during this work

Other agents' in-flight edits and a lagging replica broke `repo` repeatedly: `machine-state/🧬️schema` lacked `Placement` (stale file from Dec 11; restored from HEAD content), then `host-capacity` imports `cargoSelectionPeakHintV1` that `cargo-grant` no longer exports.
