# semio-plugin-tests-14-2: 34/34 (2026-11-28)

Plain cargo -j 2, target /Users/ueli/t/src-pt7 (deleted), RUST_MIN_STACK=128M, one test per process (`$T/pt7-each.sh`, `$T/pt7-run.sh`, `$T/pt7-crate.sh`). Final run: 34 PASS, 0 FAIL. Paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

## Fixed (child_content_view, group_undo, a_child_survives)
1. Stepped ladder in the one-shot test job (test only, product was right). New `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-x/🪜️composite-child-ladder/🦀️.rs` (`CompositeEditLadder`, modelled on cad add-object): command staging, parent seal via snapshot staging, lookup, read cursor, child custody, editor cursor, `take_authority`, then `ChildEmitPreparation::admit_owned_qualified`, plus its controlled close. `TestAppCommandJob` (`...-x/🦀️.rs`) runs it only when the parent snapshot declares the edited child (new children keep the direct unqualified emit), builds the emit with the shared `test_composite_parent_mutation()` (added next to the reducer in `🔬️plugin-runtime-plugin-builder-contract/📋️clipboard-and-retained-command-fixtures/🦀️.rs`), and retires the ladder in its close chain. The test contract now funds `TEST_APP_COMMAND_WORK_UNITS_PER_STEP = 256` (was 1; the ladder rungs need more than one unit per turn).
2. `drive_test_archive_load` (`🔬️plugin-runtime-plugin-builder-contract-part-4/📚️archive-load-reload-and-revert/🦀️.rs`) polled forever without renewing turns or running maintenance; it now renews the fixture turn and runs `maintenance_step` per iteration, bounded by `maximum_turns`.
3. Test child could never reload: `TestMemberStoreProducer::SnapshotOpen` was `UnsupportedMemberSnapshotOpen` (always Decode). New generic `PackMemberSnapshotOpen<P>` (pack decode, same shape as `RecursiveBranchSnapshotOpen`) in `🔬️plugin-runtime-plugin-builder-contract/👥️interaction-presence-and-child-fixtures/🦀️.rs`; `🧷️companions/🍌️tests-05` gained the `semio-framework-value-retirement-owner` dependency (Cargo.lock updates automatically).

No product code changed (temporary `[DEBUG]` edits in store crates were reverted; none remain).

## Open
- `RecursiveBranchSnapshotOpen` (tests-08 part-1-x) still duplicates `PackMemberSnapshotOpen`; it can become an alias of it (tests-08 depends on tests-05).
- Other crates sharing this job (tests-16/part-3, 11-2, 09-2, 10, 08, 12-2) were NOT verified: tests-16 does not compile because of peers' in-progress errors in part-3 sources (unrelated undefined `operations`/`native_pages`), and I stopped the other runs at the coordinator's request (low disk).
