# triage2d report: why 35 of 119 2D editor unit tests failed

Package `semio-s-artifact-puzzle-2d-unit-tests` (`--lib`), manifest `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml`.

## Result

After the two fixes below, the 2D unit lib runs 119 passed, 1 failed (`unit2.log`, `T/🗑️generated/triage2d/`). The 34 other failures are gone. The new law `a_root_changed_in_place_forgets_its_derived_forms_and_leaves_clones_untouched` was added after that run and was not run on its own. The earlier run did compile, so the lib was a different state then. One extra test makes the lib 120 tests.

The one remaining failure is a heap-accounting law, not a dispatch failure. See "Open item".

## Root cause 1 (28 tests): the testkit read the wrong effect variant

- `Effect::LoadDocument` does not reach a mounted caller. A retained or typed operation publishes its emitted `Effect::LoadDocument { pack, spr }` as `Effect::LoadOperationDocument { pack, spr, origin }`, stamped with the operation's origin.
  - The conversion is in `🧰️framework/…/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`, lines about 533-540 (`let effect=match effect{Effect::LoadDocument{pack,spr}=>Effect::LoadOperationDocument{…}…}`).
  - The file is unchanged against HEAD. The conversion was added by commit `ee3a328d0bc` (🚩️765), so it is not from today's lanes.
- The 2D testkit `load_example` and `import_board` (`✏️editor/🧪️tests/🧰️testkit/🦀️.rs`) matched only `Effect::LoadDocument`. They counted 0 loads, which is the `left: 0, right: 1` assertion at line 437.
  - The `setActiveExample` route itself was fine: `puzzle2d_active_example_emit` still emits one `LoadDocument`.
  - The CAD testkit already matches both variants (`📐️cad/…/🧰️command-fixtures-and-retained-lanes/🦀️.rs:42`).
- The `B54PUMP` lines were s3d-latency's print-only debug tracing, and the coordinator says it is removed. They were noise, not the cause.

Fix: `whole_document_load(&Effect) -> Option<(&Vec<u8>, &Vec<u8>)>` in the 2D testkit accepts both variants. `load_example` and `import_board` use it.

## Root cause 2 (7 select-tool tests plus the history law): stale derived caches after an in-place diff apply (2D lane regression)

- The 2D lane gave `Puzzle2dPlaySnapshot` shared derived cells: `projection` (board JSON and kind catalogs) and `entity_index`.
  - They are shared with clones, `Arc`-style.
  - `ColdMutationDiff<Puzzle2dPlaySnapshot>::apply` (`✏️editor/📸️snapshot/🦀️.rs`, about line 130) mutates the typed root in place through `Arc::make_mut`. It reset only `value`.
- After a drag or transform, the root still carried the previous document's projection and entity index.
  - The painted preview then served the old board, for example `the preview paints left at (-200.0, 0.0), the corpus says [-120.0,40.0]` in `select-tool-history`.
  - A clone made before the apply also kept sharing the cell the changed root kept.
- Fix: `Puzzle2dPlaySnapshot::forget_derived(&mut self)` in `📸️snapshot/🌱️play-snapshot-authority/🦀️.rs` resets `value`, `projection` and `entity_index` to fresh cells. `apply` calls it. The fields are private to the authority module, hence a method.
- Test: `a_root_changed_in_place_forgets_its_derived_forms_and_leaves_clones_untouched` in `🧪️tests/🔬️unit/⚡️hot-path-cost-laws/🦀️.rs`. The end-to-end pin is the select-tool history law itself, which passes again.
  - A direct diff-apply test would need `Puzzle2dDiff` and `MutationOutcome` internals that the unit-tests mirror crate does not export.

## Open item: `original_node_emission_publishes_and_undoes_with_exact_receipts` (1 failure)

`🧪️tests/🔬️unit/📤️original-emission/🦀️.rs:16` asserts that each publication turn's observed heap equals its posted payment.

| | requested bytes | released bytes |
|---|---|---|
| observed in publication turn 0 (`addNode`) | 87461 | 48384 |
| paid | 59607 | 34179 |

- The numbers are deterministic. This is an accounting law, not a gesture failure.
- Disproved: the 2D entity index. I swapped `entity_label` back to the scan; the numbers were identical.
- My `forget_derived` accounts for 328 bytes of the requested side, the two fresh `Arc` cells. Without those resets the observed requested bytes were 87133, so the cause is about 27.5 KB requested and 14.2 KB released elsewhere in that turn.
- I could not baseline it on HEAD, because the worktree is shared and git writes are forbidden. Likeliest owners:
  1. the s-diff lane's `apply` (`◻️2d/…/🧬️schema/🔺️diff/🦀️.rs`, new `install` helper that retires per field with `std::mem::drop::<T>` instead of one `retire_projection`), which changes which allocations happen inside the paid preparation unit;
  2. the s3d-latency lane's quote funding in `…/📬️publication/🏃️mounted-run-and-pump/🦀️.rs` (`publication_turn_funds_quote`).
- Neither is proven. Whoever owns the s-diff lane should rerun this single test with their apply temporarily on the old whole-clone body. Command:
  `LANE=x bash T/native-tests.sh <log> 4000 --manifest-path <unit manifest> --lib -- original_node_emission`

## 5D (coordinator addendum)

Same family, different symptom. Verified: `unit-2` lib (`🖐️5d/…/🧪️tests/🔬️unit-2/📦️packages/🦀️rust/Cargo.toml --lib`, log `u5d.log`) runs 110 passed, 2 failed. Both chunked-pick tests pass now.

- `a_gap_in_a_chunked_pick_is_a_typed_framework_refusal` and `a_chunked_pick_lands_as_one_whole_document_load_through_the_framework_staging` fail with `UI dispatch rejected unknown action key 'importSnapshot'`.
  - Cause: 5D `importSnapshot` is now a declared COMMAND, not an action. The 5D testkit `dispatch_through_action` always called `dispatch_fixture_action`, whose action registry has no such key. The framework text is at `🧰️framework/…/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:239/243/465`.
  - The framework still stages chunks on the command route, `🚦️actions/🦀️.rs:350`.
  - Fix: `dispatch_through_action` (5D testkit) now goes through `dispatch_declared`, which resolves the declared command address first, as the shell does.
  - The same test also matched only `Effect::LoadDocument`. `🔬️unit/📤️import-export-and-menus/🦀️.rs` now accepts `LoadOperationDocument` too.
- Still failing, different root: `kit_in_retained_import_media_enforces_exact_media_max_plus_one_before_decode` (`🔬️unit/🔌️in-port-and-lane-verbs/🦀️.rs:54`) and `rewrite_in_applies_one_native_edit_and_refuses_a_foreign_schema` (`:284`). Both `expect_err` on `finish_original_import` and get `Ok(())`: the plus-one and foreign-schema media are no longer refused, while the exact-max import still applies.
  - They go through `advance_original_media_import`, not `importSnapshot`.
  - The refusals live in `🖌️session/📥️snapshot-import/🦀️.rs` (`puzzle5d_decode_import_fragment` line 132 and `puzzle5d_rewrite_import` line 171). The 5D lane's diff there only changed the snapshot row accessors, so they are not obviously at fault.
  - Likeliest: the framework completion path now swallows a refused media import. Candidates are the uncommitted edits in `…/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs` and `🖼️render-surface/🦀️.rs`, and in `…/📜️declaration/🎞️media/📥️original-media/`. Not isolated.

## Also found (not mine to fix)

- 3D testkit `🧪️tests/🧰️context/🎛️settle-and-dispatch-drivers/🦀️.rs:137-143` counts only `Effect::LoadDocument`. It has the same stale-variant pattern. Not in this ticket's failing set, so I left it.
- Running the whole `◻️2d/Cargo.toml` workspace with `--lib` fails to compile in `semio-s-artifact-puzzle-2d-text-inverse` (a mirror of `✏️editor/🧰️kit/🔗️create-node-source/🧪️tests.rs`). It imports `store::os_store::snapshot_read::SnapshotReadRegistryHandle`, which was moved to `store::SnapshotReadRegistryHandle`, and `semio_framework_value_clone_source_testing` is missing. That is another lane's in-progress framework move. Target the unit-tests package with its own manifest instead.
- Cargo for the 2D editor crates peaks above the warden's 9508 MB cap when the host is under pressure. The run is cancelled with exit 143 and the wrapper then hangs, as `wrapper-watchdog.py` documents. Rerun when the host is quieter.

## Files changed

- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs`
- `…/✏️editor/📸️snapshot/🌱️play-snapshot-authority/🦀️.rs` (new `forget_derived`)
- `…/✏️editor/📸️snapshot/🦀️.rs` (apply calls it)
- `…/✏️editor/🧪️tests/🔬️unit/⚡️hot-path-cost-laws/🦀️.rs` (new law)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs`
- `…/🖐️5d/…/✏️editor/🧪️tests/🔬️unit/📤️import-export-and-menus/🦀️.rs`

Logs: `T/🗑️generated/triage2d/` (`unit2.log` is the 2D 119/1 run, `u5d.log` the 5D 110/2 run). Delete `🗑️generated` when the ticket closes.
