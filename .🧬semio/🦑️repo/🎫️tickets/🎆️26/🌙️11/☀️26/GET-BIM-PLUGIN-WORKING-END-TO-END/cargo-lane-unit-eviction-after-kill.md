# Cargo lane evicted finished units after a killed pass (2026-12-06)

## Cause

The line `[repo cargo] lane pcec8c6 is 78 % full: removed 410 build unit(s) ... (superseded by a newer variant)` in `gest-tf3.log` comes from `pruneLaneUnitsV1` (`unit-cache/🧹️gc/🪦️lane-units`), which runs in `acquirePooledLaneV1` before a build enters a lane. It removes a unit when no build since the start of the 4th most recent recorded build used it and a same-crate, same-kind twin was used.

Three defects made that rule evict the work of killed attempts:

1. Every lane entry recorded a build start (`lane.builds`), killed or not. The gestures attempts (`gest-run7` to `gest-run10`, `gest-tf1` to `gest-tf3`) were SIGKILLed during setup or compile, so a run of dead attempts moved the 4-build reference window past the units an earlier killed pass had finished. Those units then counted as unused and went as soon as a twin existed.
2. A dead holder's marker was deleted by `laneLiveV1` without noting that its build never ended, so nothing could tell an interrupted build from a finished one.
3. `pruneLaneUnitsV1` ignored the restart hold (`laneRestartHeldV1`) that the other collector (`collectUnitsV1`) honors, and the cargo launcher never set a hold when its lane body ended abnormally. The hold existed only for the native component pass.

The 8-entry `lane.builds` was also shorter than a plausible kill streak (11 attempts in this ticket).

## Fix (at the owner)

- `unit-cache/🧵️lane/🟦️.ts`: `lane.builds` carries `interruptedMs`; `countedLaneBuildsV1` (pure) drops interrupted starts; `readLaneBuildsV1` returns only counted builds; `recordLaneInterruptionV1` is new; `enterLaneV1` uses one start value for the record and the marker; `laneLiveV1` records the build of a dead holder's marker as interrupted before removing the marker; `holdLaneV1` marks the newest build interrupted.
- `unit-cache/🧹️gc/🪦️lane-units/🟦️.ts`: the prune answers `held` for a lane with a restart hold.
- `launcher/🟦️.ts` (`withAgentLaneV1`): a body that does not complete holds its lane before releasing it.
- `unit-cache/🧬️schema/🔣️.json`: `LaneBuilds.interruptedMs`, updated `laneUnits` description (EN/DE), `recordedBuilds` 8 to 32.

Effect: units finished by a killed pass stay referenced until four builds that ended on their own have followed; with fewer counted builds the prune answers `no-evidence` and removes nothing.

## Tests

- `unit-cache/🧹️gc/🪦️lane-units/🧪️tests/🟦️.ts`: vectors for `countedLaneBuildsV1` against the Python oracle (`🐍️.py counted`, fixture key `counted`); a kill scenario with real SIGKILLed child processes (`📥️worker/🟦️.ts`): one pass finishes 100 units, five more attempts die before compiling, then the prune runs: the 100 units and their twins stay, and the same state with the interruption evidence removed (the old behavior) prunes all 100; hold and clear-on-entry; the launcher holds on an incomplete body. The stale source-order assertion for the pool (`entered=enter(`) is fixed.
- Result: `lane-units` 10 pass, `restart-hold` 7 pass.

## Follow-up: tests reaching the live store in a command snapshot

Failing: the launcher test "isolated Cargo stores are removed on every owner settlement ..." and the owner-checkpoint test "the selected writer publishes a pack that the next selected writer restores". Both fail with "A test reached the live repository store of the checkout .../repo-N", on the fleet and locally whenever the run reads a command snapshot (`SEMIO_TEST_FILE_OFFLOAD=never` reproduces it here).

### Cause
`privateRepositoryParentsV1` put the private repository below `<checkout>/.cache/test-sandbox`, and inside a command snapshot the checkout is the snapshot root. A checkout-bound invocation (`withBuildTestInvocationV1`) then resolves any workspace below the snapshot root with `ownedWorkspaceOfV1` (authored vector `snapshot-caller-below-its-snapshot`) to the original checkout, so `readInactivePublicationDataV1` opened the original's live lease partition, which the test process fences. The machine-state or store-root resolution of the worker was not at fault.

### Fix
- `repo/library/🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts`: the sandbox parent is taken from the original checkout when the process runs in a snapshot (`frozenOriginOfV1`), so the private root never lies below the snapshot root.
- `framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🧬️schema/🔣️.json`: `SEMIO_PRIVATE_REPOSITORY` joins `sandbox.environment`, so destroying storage in the process's own private repository is admitted wherever it lives.
- `repo/library/🧪️testing/🧫️private-repository/🟦️.ts`: `close` retires the private root before it unsets `SEMIO_PRIVATE_REPOSITORY` (the capability needs the variable during retirement).

### Tests
Launcher, owner-checkpoint, shared-lists and lane-units test files pass through `repo test-file` (4 of 4, run with the command snapshot active); root-capability test passes. Promoted with `SEMIO_REPO_SEAL=promote`.
