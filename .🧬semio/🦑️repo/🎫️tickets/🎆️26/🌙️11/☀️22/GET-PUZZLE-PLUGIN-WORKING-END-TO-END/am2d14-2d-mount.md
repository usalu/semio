# 2D mount of the funded Artifact store preparation (am2d14)

## Change
- `✏️editor/🧰️kit/🦀️.rs` (crate `semio-s-artifact-puzzle-2d-kit`): the cold `Puzzle2dArtifactStorePreparationFactory` and `Puzzle2dArtifactStorePreparation` (`mutation.inverse` + `apply_diff_cold` + `Arc::new(post)`) are deleted. `puzzle2d_artifact_store_preparation_factory()` returns `store::mutation_apply_preparation_factory::<Puzzle2dPlaySnapshot, Puzzle2dMutation>()`; `puzzle2d_standalone_artifact_store_preparation_factory()` wraps it in `operation_wire_preparation_factory(.., prepared_operation_wire_source, |_| None)`.
- `✏️editor/🧠️artifact-editor/🦀️.rs`: the standalone `build_artifact_store_one_item_preparation_factory` uses the standalone variant, the document store owners use the plain one, and the semantic birth bytes are `factory_arc_birth_bytes::<PagedOneItemPreparationFactory<_, _, MutationApplyEdit<_, _>>>()` (same as 3D).
- The history lane stays `ColdMutationApplyFactory` (unchanged, as in 3D).

## Emission test (`✏️editor/🧪️tests/🔬️unit/📤️original-emission/`)
- `🔣️.json` keeps `nodeId`/`visibleCounts` (python oracle unchanged and green) and gains `tools` (every one of the 36 `Puzzle2dMutation` kinds -> a registered Artifact-lane tool id), `setup` (3 nodes, one edge, one region, one kind compatibility, all emitted) and `cases` (36 admitted, one per mutation kind, plus 2 refused). `🧬️.json` schema describes them.
- `🦀️.rs`: the emission loop is now `emit(app, verb, mutation) -> (terminal text, fault)` (every turn still asserts heap == posted progress and one family receipt per paid turn); the original node test uses it; new test `every_emission_case_publishes_and_undoes_with_exact_receipts` seeds the document through emissions, applies `apply_puzzle2d_mutation` (cold) in parallel, asserts document equality with the cold result, one history entry, undo restores the document, redo restores the edit; refused cases leave document and history untouched.

## Proof: the mount compiles, and the funded engine in 2D is NOT green yet
Runs (manifest-path runs; the 2D packages are outside the root workspace, `-p ... --features` is refused):
- `🗑️generated/am2d14-3.log`: unit-tests package, `--lib original_emission`, exit 101. Both tests fail: the original node test (which passed on the cold route) and all 38 cases, at the first publication turn after the intake, always identical: `publication turn 1: op N 'addNode'`, heap `(requested 60696, released 8392)` vs posted `(60176, 8392)`: 520 bytes are allocated and not posted (same defect family as the 3D 232-byte gap at turn 55). Turn 0 and the intake turn match.
- `🗑️generated/am2d14-4.log`: unit-tests package, all lib tests except original_emission, 88 passed, 34 failed. Every failure is the same fault from any edit dispatch (`applyBoardEvents`, `addNode`, region create, rotate, translate, close): `UnsupportedOwner: original receiving frame requires its original recovery loan`, raised by `owner_close_demands` in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs:512` when a receiving effect (original close, birth or semantic effect) is not Empty at close quote time. The cold route never reached it.
- Not run (blocked by the two findings above): the remaining package targets and `cargo check --lib` without features.

## Attribution (not engine edits)
- The two findings are engine/framework behaviour exposed by the mount, not 2D wiring: the preparation is exactly the 3D one. Candidate for the 520 bytes: lazily filled caches of `Puzzle2dPlaySnapshot` (`value`, `derived`/entity index in `📸️snapshot/🌱️play-snapshot-authority/🦀️.rs`) read inside a funded turn; to be proven by a per-allocation probe.
- The recovery-loan fault needs the store driver to run `pending_receiving_recovery`/`finish_receiving_recovery` of the funded preparation before quoting its close demand; the old cold preparation had empty stubs, so no driver ever did.

## Update: engine extent fix (coordinator-approved)
- `◻️2d/.../🧬️mutations/🧳️retained/🦀️.rs`: added `record_extent(effect,&result)` (same as 3D) before `conclude` at the 3 reply sites (decision, inverse, third reply).
- `🗑️generated/am2d14-6.log` (emission after the fix): the 520-byte heap gap is gone; no left/right mismatch remains. All 38 cases now stop at the framework seam shared with 3D: `InvariantViolated: post close requires its resident receiving frame` (paged-one-item, not touched).
- `🗑️generated/am2d14-7.log`: 2D retained-mutation package `--features testkit`: exit 0 (2, 11, 2, 22, 3 passed).
- Still open, framework-owned (3D agent): that post-close seam and the 34 lib failures `original receiving frame requires its original recovery loan` (`am2d14-4.log`). Rerun emission + unit lib after it lands: runner `am2d14-run.sh <n> --manifest-path <unit-tests Cargo.toml> --features testkit --lib [original_emission]`.

## Update 2: after the paged-one-item source-close fix (am2d14-8, am2d14-9)
- Unit crate lib (`am2d14-8.log`): 108 passed, 3 failed. The `original recovery loan` fault is gone (0 occurrences). Remaining: `original_node_emission...` and all 38 emission cases (heap gap at publication turn 9, the source-close turn, e.g. requested (110768, released 86631) vs posted (25384, 4808)), and `deleting_an_edged_handle_keeps_the_board_parseable` (`post close requires its resident receiving frame`, a delete reaches the post-close seam).
- Limits: `recorded-kinds` tests moved from the `2d-unit-tests` mirror to the `unit-2` mirror (`🔬️unit-2/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`, plus testkit/session/import_snapshot re-exports); `repo limits ... --strict` no longer reports OVER (2d-unit-tests 3702 of 4000).
- unit-2 lib (`am2d14-9.log`): compiles; 16 passed, 11 failed: 10 agent_lane/clipboard/lock tests and `recorded_kind_tests::force_layout_emits_only_node_moves`, all with a heap mismatch `left: (64, 0)`, to be attributed (same mount family).

## Update 3: unit-2 move repaired, cargo check
- The 11 unit-2 failures `left: (64, 0)` were caused by the move, not by the mount: the unit-2 crate lacked the `semio-framework-value-testing-allocator` dev-dependency (and its `use ... as _;`), so no heap was observed. Fixed in `🔬️unit-2/📦️packages/🦀️rust/Cargo.toml`, its `🦀️.rs` and `◻️2d/Cargo.lock`. Result `🗑️generated/am2d14-12.log`: 27 passed, 0 failed (including `recorded_kind_tests`, clipboard, lock and agent-lane tests).
- `cargo check --lib` (no features) of `semio-s-artifact-puzzle-2d`: `🗑️generated/am2d14-13.log`, exit 0.

## Update 4: after ✏️s sync and the begin_seal accounting fix (am2d14-31..34)
- 2D-side fix: `#![recursion_limit = "512"]` in `◻️2d/🏅️standards/🔖️1/📦️packages/🦀️rust/🦀️.rs` (`semio-s-artifact-puzzle-2d-v1` hit "queries overflow the depth limit", `am2d14-28.log`).
- Unit lib (`am2d14-32.log`, `--test-threads=3`; `-31` was cancelled by the memory warden): 103 passed, 8 failed.
  - emission test + 38 cases: heap gap at publication turn 12: requested/released (33971,120048) vs posted (31451,117528), both 2520 bytes over, net equal (framework side).
  - `deleting_an_edged_handle_keeps_the_board_parseable`: `post close requires its resident receiving frame` (framework seam).
  - 5 `select_tool_transaction_tests` (nudge, rotate/scale, mixed lock, HUD move, streamed gesture): the dispatch result carries 2 history rows where 1 is expected (the previous edit's row appears in the next dispatch's patch); not yet attributed.
- unit-2 lib (`am2d14-33.log`): 27 passed. `cargo check --lib` (`am2d14-34.log`): exit 0.

## Update 5 (select_tool_transaction_tests, 2 rows vs 1)

Cause, read from the failing log am2d14-32: the extra row is not the previous edit. It is `seq: 1`, the seed row (`action_id: "apply"`, `transaction: None`, op_lines = the genesis kinds). The 2D testkit `seed_board` ingests the board through `ingest_operations_text`, which only invalidates the history cache and leaves the seed's seq in `history_dirty_sequences`. The first dispatch's `history_patch` then carries seed (seq 1) plus the real edit (seq 2), so `committed_edits` and `edit_rows` count two. Later dispatches in a loop are unaffected; the failing assertions are on the first dispatch of each test.

Fix (2D testkit, root): `seed_board` in `E/🧪️tests/🧰️testkit/🦀️.rs` now delivers the seed row immediately with `block_on(app.0.history_snapshot())`, which takes the dirty set, so the first dispatch's patch holds only its own edit. No funded-path change and no assertion change.

Rerun: `am2d14-35.log` (`--lib --features testkit -- --test-threads=3`). See the end of this file for the outcome.

Result (am2d14-36.log, `--lib --features testkit -- --test-threads=3`): 108 passed, 3 failed (was 103 passed, 8 failed in am2d14-32). All five `select_tool_transaction_tests` pass. Run 35 hit E0463 (shared cache pruned) and was rerun as 36.

Remaining failures, all framework-side and left alone:
- `original_emission::original_node_emission_publishes_and_undoes_with_exact_receipts` and `every_emission_case_publishes_and_undoes_with_exact_receipts`: heap accounting gap at a publication turn (3D agent owns).
- `deleting_an_edged_handle_keeps_the_board_parseable`: `post close requires its resident receiving frame` (3D agent owns).

Note: the emission gap has moved since am2d14-32. Publication turn 0 now shows requested/released `(110657, 2286)` against posted `(106067, 0)`, and turn 2 of delete-node-with-edge `(30906, 16532)` against `(12114, 7136)`. The mismatch is on the framework's posting side, not in the 2D mount.
