# Lane s5d: 5D editor precompute and per-interaction document cost

Base: `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/` (`E` = `✏️editor`).

## Claims verified

| Item | Claim | Verdict |
| --- | --- | --- |
| 11a | `ring()` scans the (2r+1)^3 cube and filters to the shell | True. Now enumerated directly. |
| 11b | `remove` scans linearly | Mostly false. It already scans only the touched cell and uses `swap_remove`; cells hold a handful of grips. No change; a test pins cell-local removal. |
| 12 | Whole-document and per-volume `to_value`/`from_value` at run start | True: `puzzle5d_document_from_snapshot` (value hop of the whole snapshot), `puzzle3d_snapshot` (whole planner snapshot re-decoded), `editor_target_volume` / `editor_part` / `schema_part` (per entity). All replaced with typed conversions. |

## Changes

1. `E/🧠️precompute/📐️geometry/🦀️.rs`: new `shell_offsets(ring)` yields the hollow shell in the same lexicographic order the cube scan used (so `nearest` tie-breaking is unchanged), at `24r^2+2` cells for `r>=1`. `ring()` uses it.
2. `E/🧩️entities/🦀️.rs`: field-by-field typed conversions `editor_part_of`, `schema_part_of`, `editor_fastener_of`, `schema_fastener_of`, `editor_target_volume_of`, `schema_target_volume_of` (scale union mapped explicitly; an editor scale that is neither a number nor three numbers is refused as before). `puzzle5d_document_from_snapshot` now converts parts, fasteners and target volumes typed; only the small document-level records (meta, kind catalogs, kind compatibility) take a value hop. `puzzle5d_snapshot_from_document` uses the same typed part, fastener and volume conversions. New `puzzle5d_editor_projection_dsl` borrows the per-root cached projection.
3. `E/🧠️precompute/🦀️.rs`: `puzzle3d_snapshot` wraps the typed planner snapshot with `Puzzle3dPlaySnapshot::from_typed` instead of encode/decode; `editor_part` and `schema_part` use the typed conversions; `Puzzle5dPlannerBoard::new` no longer clones the whole document (parts and fasteners included) to build its catalog-only document.
4. `E/🧠️precompute/🪣️fill/🦀️.rs`: provisional `create_part` and `create_target_volume` ops convert typed; the value-hop `editor_target_volume` is gone. `editor_part` no longer returns a `Result`.
5. Clipboard (`E/🕹️interaction/🦀️.rs`): `puzzle5d_copy_fragment` and `puzzle5d_cut_operations` no longer project the whole document (cut previously did a full pack-value copy plus a full `from_value` per cut). They select straight off the typed snapshot and convert only the selected parts and fasteners. The closure select is one shared `selection_closure` with hashed lookups (was `Vec::contains` per fastener per selected id, O(F x K)); `copy_selection_local` uses it too.
6. Render, engagement and measure paths (`E/🧭️view/🦀️.rs`, `E/✍️artifact-editor/🦀️.rs`): each call did three O(doc) conversions (cached dsl to pack value, to dsl, `from_value` into the document). New `scene_from_snapshot[_with_interaction]` builds the scene with one typed projection; six call sites in the artifact editor use it, and the paste path reads the document typed too.
7. Snapshot import (`E/🖌️session/📥️snapshot-import/🦀️.rs`): `snapshot_rows` and `snapshot_kind_compatibility_rows` converted the whole cached projection to a pack value and cloned the row vector on every cursor step (O(rows^2) per import, plus a document copy per step). They now borrow the cached projection (`&[DslValue]`); only the one row being parsed is cloned.

## Tests added

- `E/🧠️precompute/📐️geometry/🧪️tests/🔬️unit/🦀️.rs`: `shell_offsets_equal_the_filtered_cube_and_cost_quadratic_in_the_ring` (brute-force reference, same order, rings 0..9; exact count `24r^2+2` at rings 64 and 200, which a cube scan could not do cheaply) and `point_grid_nearest_with_huge_reach_and_cell_local_removal`. The existing rstar-oracle law still covers `within` and `nearest`.
- `E/🧪️tests/🔬️unit/📤️import-export-and-menus/🦀️.rs`: `typed_snapshot_projection_equals_the_value_hop_reference_for_every_shipped_example` keeps the old value-hop projection as an independent reference and compares it with the typed one for all three shipped examples, then re-admits the typed result.
- `E/🧪️tests/🔬️gesture-kinds/🦀️.rs`: `typed_copy_and_cut_selection_equal_the_document_closure_reference` (part, fastener, mixed and empty selections against `copy_selection_local`).
- Unchanged and still required: `🎞️fill-run.json` law and `fill_run_job_step_stays_below_the_interactive_ceiling_on_the_largest_examples`.

## Test results (T/native-tests.sh, LANE=perf)

- `kind-catalogs` crate (geometry tests): shell equivalence law, cell-local removal law and the rstar oracle law pass.
- `host-admission` crate lib: 66 passed, 0 failed, including `fill_run_job_matches_the_language_neutral_fill_run_fixture`, `fill_run_job_step_stays_below_the_interactive_ceiling_on_the_largest_examples` and the new typed copy/cut law.
- `unit-2` crate lib: 108 passed, 4 failed (see below), including the new projection law and the clipboard laws.

## Environment findings

- `5d/Cargo.lock` was stale (a new `semio-os-store-durable-group-commit` package from another lane), so `--locked` refused every 5d test run. I ran `cargo metadata --offline` once in `5d/`, which added only that package to the lock. No other lock entry changed.
- Not caused by this lane: four `unit-2` tests fail with `UI dispatch rejected unknown action key 'importSnapshot'` or a foreign-schema refusal (`a_gap_in_a_chunked_pick_is_a_typed_framework_refusal`, `a_chunked_pick_lands_as_one_whole_document_load_through_the_framework_staging`, `kit_in_retained_import_media_enforces_exact_media_max_plus_one_before_decode`, `rewrite_in_applies_one_native_edit_and_refuses_a_foreign_schema`). The action key is rejected before any code this lane touched runs. The other 108 `unit-2` tests pass, including the new projection law and the clipboard laws.

## Left alone (small, bounded by catalog size, not document size)

- `puzzle3d_snapshot` kind compatibility and `puzzle3d_kind_catalogs` catalog renaming still use one value hop each per run start (O(catalog), not O(parts)).
- The scene still owns a copy of the document per build. Sharing it behind an `Arc` needs a change to the scene type used by both windows, which is wider than this lane.
- `push_mutation` in the importer sums page lengths per mutation, bounded by the small constant page count.
