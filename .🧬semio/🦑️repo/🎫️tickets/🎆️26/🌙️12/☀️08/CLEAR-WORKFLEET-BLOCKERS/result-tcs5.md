# TCS5: library typecheck, third pass

Measure: `bun --smol tsc -p` over library + shared-worktree (same program as TCS4, tsconfig in scratchpad `tcs3/lib9.tsconfig.json`). Before 195, after 136 (59 fewer). No cargo run; no git command.

## Done (test-first, each test file run with bun)
- Stage cargo bounded capture (`stage-run/🦀️cargo`): `createStageCargoCaptureV1` (per-stream UTF-8 decoders, fragmenting of long lines, noise dropped, pinned run reference, bounded tail, `truncated`), schema `Cargo` got `maximumTailBytes`, `maximumLineBytes`, `boundedCommands`, `messageFormat`; text `cargo.truncated` (en/de); ingress uses it. retention.test 8/0.
- Stage patch: `patchCargoArgumentsV1`, `requireLiveDoor` on spawn, `patchLiveOmit` in protocol, text `stage.pinned-input-changed`. patch test 5 pass, 2 fail (the patch-stage overlay flow in `stageCargoV1`, `.real` overlay identity, "ambiguous stage inputs", pinned input check, is not implemented; large).
- Unit-cache pin/evict: schema `Eviction.unitKeys/omittedUnitKeys`, `UnitEntryVariantName`, `layout.pins`, `pins` policy; `pinUnitV1`/`pinDirectoryV1` (store), `pinnedUnitEntriesV1` (holders), plan skips pinned entries, collector reports `pinnedEntries` and now records `unitKeys` evidence. holders 15/0 (was 3 failing), canonical evicted 1/0. Rust twin NOT done: the native `cargo-unit-hashes` area does not honour pins.
- Graph identity: receipt `graphDigest`/`graphConsistent` (schema, capture), `SnapshotReadV1.graph`, `snapshotKeyV1` keyed by graph, plan binds inconsistent digest cut when graph-consistent. graph-identity 8/0, read 6/0.
- Snapshot door: new `🌐️remote-only` module (schema, `snapshotRemoteOnlyRefusalV1`, store access, refusal in door and in `snapshotRunV1`), text `remote.refused`, `storeGateTextV1`; `snapshotJournalExplicitlyDisabledV1` (change-journal 1/0; not wired into the sweep). remote-door 6/0.
- Disk watermark/resident: `criticalSeconds` policy, `cgroupMeasuresV1` platform/level, critical trip, `createOverBudgetWarnWatchV1` (pressure tests 4/0), `sliceUnmeasuredBookingV1` (1/0, added beside `sliceUnmeasuredShareV1`, NOT wired: the old test `📐️unmeasured-share` states the opposite rule (raise to share vs cap); owner decision), `sliceSilentV1` + `sliceSilence` policy (pure test passes, pool does not use `silence` yet: 3 pool tests fail), compact-backoff fixture row `hostExitCode` (5/0), `remoteGrace` policy (grace table passes, race tests fail: runner race not implemented).
- Lane/gc: `reclaimUnitStorageV1` (was imported dynamically but missing) and `relayoutLeftovers` policy (relayout 2/0), `queuedWorkspaceKeysV1` + `profileLivePortV1(store,now,capacity)` (queued-lane 1/0, units 2/0), `growth.reservationFile` (growth 2/0), `UnitImagesV1` import in a test.
- Wiring left by TCS4: the four collectors (lane-units, relayout-leftovers, temporaries, incremental) now pass `root` to `removeCargoGcTreeV1` (tests 10, 2, 5, 7 pass; tree 13/0). `compilerReleaseV1` fills `targets` from `rustc --print sysroot` + `toolchainContentV1`, memoised beside the release memo; verified on the real rustc (8 targets, second call 0.2 s); toolchain 4/0.

## Not done
- Lane pool placement/relocation (`laneAsidePathV1`, `relocateIdleHomeLanesV1`, `resumeLaneRelayoutV1`, `laneLearnedBytesV1`, `requireLaneFitV1`, `hostFreeReservePercent`): large aside-relayout design, untouched.
- Pool silence integration, remote race in the test-file runner, patch-stage overlay flow (above).
- Rust twin of pins for native unit-hashes gc.
- Everything else of TCS4's list (held-run/retained-browser/successor/prepared set, schema+Rust items, funding, HLD held-put area) untouched.
- snapshot dir has one unrelated pre-existing failure needing `SEMIO_TEST_SNAPSHOT_WORKER`; `snapshot/🧪️tests/🟦️.ts` was not completed.

## Verified by
bun test per file (listed), tsc 195 -> 143 -> 136. Not run: cargo, repo test, repo typecheck.

INSTALL REQUEST (TCS5): stage-run cargo/patch/schema/texts, unit-cache schema+store+gc+units+fleet identity, cas holders+collector, snapshot (graph-identity, read, door, remote-only, texts, schema), change-journal, store-gate, resident pressure/quiet/limit/policy, test-file policy, host-capacity fixture, plus touched tests.
