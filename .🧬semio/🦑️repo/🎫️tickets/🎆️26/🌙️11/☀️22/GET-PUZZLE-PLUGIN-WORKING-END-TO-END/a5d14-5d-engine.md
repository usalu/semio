# 5D funded edit engine landed (a5d14)

## State
- All 41 edit types of the 5D catalogue are funded; every case equals the cold path.
- Live test run `🗑️generated/a5d14-live-test.log` (exit 0): target `retained-mutation` (118 corpus cases; laws frozen, halving, cancelling, sizes, catalogue 41 types) and target `selection` (35 cases, 4 laws), both green on the live sources.
- `cargo check --lib` on the live host crate green: `🗑️generated/a5d14-live-check.log`.
- Pre-landing proof in the staged generic form: `🗑️generated/a5d14-b3.log`.

## Design (option B, closure limit)
- The enum crate closure (about 154 KB) cannot take the 230 KB engine within the 256 KB limit, so the engine is a generic crate `semio-s-artifact-puzzle-5d-retained-engine` (`Puzzle5dMutationPreparation<M: Puzzle5dRetained>`) and the enum side keeps only the variant table, leaves and tests.
- Splice leaves are owned by the engine crate and reexported by the mirror.

## Fixes made on the way
- Child body floor of the field list is one byte above the old floor (fixes "child made no progress" in splice and batch sizes).
- Frozen law compares the undo state up to fastener order for two cascade cases (`undoReorders`), because the cold inverse itself reorders reconnected fasteners.
- Cancelling law samples cut points above 256 turns (first 64, last 64, even spread) to avoid O(T^2) runs.

## Product files
- New crate `🧬️schema/🧬️mutations/⚙️retained-engine/` (lib, core, seam, listed, spliced, selection, Cargo.toml).
- `🧬️mutations/🧳️retained/` replaced (variants, leaves, tests, corpus json, selection test and json); old `🪜️listed` removed.
- Mirror and host Cargo.toml of `🌱create-part/🧪️tests/🌱️appends-part-c`.
- 5d `Cargo.toml`, aggregate `📦️packages/🦀️rust/Cargo.toml` and `📜️script.ts`, root `📋️build-owners.json`.
- Cargo.lock of 5d, bridge, fixture-sweep, hub.

## Tools
- `a5d14-land.py` (record/check/save/restore, backup in `🗑️generated/a5d14-backup`), `a5d14-stage.py`, `a5d14-seam.py`, `a5d14-mkb.py`, `a5d14-inner.sh`, `a5d14-locks.sh`.
- The `repo capacity run` CLI returned 75 (disk controller changed) for non-repo programs for over an hour; the MCP `capacity_run` tool admitted the same commands.

## Left
- 5D play-snapshot typed-root adapter (`SharedTypedRoot`, `typed_root_retained!`, per `emission5d-dec12.md`) is not mounted yet; the engine is mounted in the mutation mirror only.
- The enum-crate build gates (closure limits) were not run separately.

# Follow-up (a5d14 part 2): gate, editor mount, emission test

## Closure-limit gate
`repo limits ✏️s/🔌️plugins/🧩️puzzle --strict --language=en`: 4 OVER, none in 5D (three TRACE- markers in `🧊️3d/.../🔬️original-emission/🦀️.rs:27` and `2d-unit-tests` 4041 of 4000 lines). Scoped to 5D after my changes: `0 over, 10 near`. The new engine crate is at 80 % (3209 lines, test config).

## Cascade cases: the cold path is NOT order-unstable
My earlier `undoReorders` flag was wrong. The store applies inverse rows in reverse order (`🧪️tests/🧬️mutation-laws`, `minimum_add_inverse_obeys_store_reverse_order`: `inverse.into_iter().rev()`). The cold `deletePart`/`removePartGrip` inverses (`🗑️delete-part/↩️inverse`) emit `[createPart, connect(f1@0), connect(f3@2), connect(f5@4)]` and then `reverse()`, so applied in the store's reverse order they restore the exact base order. The old frozen law applied the rows front to back. Fixed: the law now applies `rows.iter().rev()` and asserts `state == base()` for every case; `undoReorders`, `by_fastener_id` and the two json flags are removed. No product change needed. `retained-mutation` target stays green (5 passed, `🗑️generated/a5d14-root.log`).

## Mount (done, compiles)
- `🧬️schema/🎞️play-snapshot/🦀️.rs`: `SharedTypedRoot` impl (both caches), `shared_typed_root_projection!`, `typed_root_retained!(Puzzle5dPlaySnapshot; diff Puzzle5dDiff; mutation Puzzle5dMutation)`, and `#[cfg(test)] mod shared_root_tests`. The cold `ColdMutationDiff`/`ColdDiffAlgebra`/`ColdMutation` impls on the play root stay (the History lane `ColdMutationApplyFactory` still needs them, exactly as in 3D).
- Host `Cargo.toml` of mut-any-5: dev-dependency `semio-framework-value-testing-allocator`. The shared-root laws (6 tests) pass inside the 35 lib tests.
- `🧰️kit/💾️store-preparation/🦀️.rs`: cold `Puzzle5dStorePreparationFactory`/`Puzzle5dStorePreparation` deleted; `puzzle5d_artifact_store_preparation_factory()` = `store::mutation_apply_preparation_factory::<Puzzle5dPlaySnapshot, Puzzle5dMutation>()` and `puzzle5d_standalone_artifact_store_preparation_factory()` wraps it with `operation_wire_preparation_factory`. The config lane keeps its cold factory.
- `✍️artifact-editor/🦀️.rs`: the three uses switched, semantic birth bytes now `factory_arc_birth_bytes::<PagedOneItemPreparationFactory<…, MutationApplyEdit<…>>>()`.
- `cargo check --lib` of the editor crate: exit 0 (`a5d14-ed2.log`).

## Emission test (written, FAILS: framework accounting gap, same family as 3D)
`✏️editor/🧪️tests/🔬️original-emission/🦀️.rs` + `🔣️.json` (41 edit types, each mapped to a registered Artifact-lane tool id, shared setup of five real edits) and `[[test]] editor-original-emission` in the editor Cargo. Log `a5d14-em2.log`/`a5d14-em3.log`. All 41 cases fail at the first publication turn that carries the large 68432-byte request (turn 31/32/34): the heap observer sees more than the turn posts. Unposted bytes depend on the payload, not on the leaf: 88 for single-text edits, 26 for selections, 136 createTargetVolume, 168 connectGrips, 376 createPart/spliceSceneRows, 384 changeDomain/description (turn 34), refusals 88. So it is payload-size dependent heap not receipted in the framework path around the engine (the typed-root adapter is pure delegation; the engine's own `sizes` law is exact), the same defect the 3D agent saw (232 bytes). Not attributed to a step yet.

## Editor suite status
`semio-s-artifact-puzzle-5d-host-admission-tests` (`a5d14-suite2.log`): 62 passed, 6 failed, 1 ignored (Dec 2 baseline: 65 passed). Failures: fill (4: `setFillCount`, finalize), brush (2: `targetBrushSuggestions`, `acceptSuggestion`) with "registered fixture tool run receipt differs from its original caller authority" (receipt grant has 248 items against the authority's 64: a demand-sized grant instead of the caller authority), and `world3d::every_world_instance_names_a_mesh…` with `UnsupportedOwner: original receiving frame requires its original recovery loan` at document load. Not run: `v1-unit-tests`, `puzzle5d` lib tests (a combined run was killed by the memory warden at 2500 MB, exit 143 `a5d14-suite1.log`).

## Tooling note
`repo capacity run` CLI returned 75 for non-repo programs; the MCP `capacity_run` admitted the same commands. `repo limits` CLI works.

## Follow-up (a5d14 part 3)

- `record_extent` (the 3D helper) now precedes every `conclude` in the 5D engine core, listed and selection files. The same change in the diff crate worsened the unposted heap and was reverted.
- Tool-run receipt grant: `ToolRunExtension::drive_turn` retained the whole turn grant (248 items) against the caller's maintenance authority (64). The turn now runs under `with_retained_loan(original_plugin_turn_grant(maintenance, retained))` and the receipt is retained with that grant. Unit law: `a_receipt_grant_never_exceeds_the_caller_authority_of_a_larger_turn` (ownership crate). Existing harness law: tool-run `retain_original_receipts` asserts `grant == policy.maintenance`.
- host-admission: 67 pass, 1 fail (`world3d` recovery loan, owned by the 3D agent).
- editor-original-emission: runs, 41 cases fail with a constant 2520 B unposted request and release at publication turn 49 (framework store path, owned by the 3D agent).
- Outside 5D: one `JsonWriteNode::Octets` refusal arm in the stdio editing-patch borrowed codec.
- Memory: runs of the puzzle5d and host-admission-tests crates need `--config profile.dev.package.<crate>.debug=0` and `codegen-units=16` to stay below the 2500 MB warden.
