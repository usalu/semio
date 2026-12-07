# Native FEM Editor, Remaining Laws, 2026-12-06

Method: native cargo, 3D lane `C:\t\fn3`, 2D lane `C:\t\fn4`, per-test runner `native-fem-each-2026-12-06.sh <2d|3d> <lane>` (150 s cap, 4 workers), build helper `b1206.sh <2d|3d> [cargo args]`. Context: `edit-command-stall-2026-12-05.md`, rounds 2 and 3.

## Root causes and fixes

1. 3D `edit_undo_redo_add_solid_sequence_settles_3d` ("original fixture render tree release remained pending under its authored caller"). `release_fixture_render` (`🧪️artifact-app-instance-laws/🔎️declared-verb-probing`) ended the previous turn once and then looped on `close_render_work_request` without ever renewing the turn: a render tree carrying a solid mesh needs many one-item release units, the first turn's grant ran out, `should_yield` broke the loop and the law reported a WorkLimit. It now renews the fixture turn before every release unit (`fixture_renew_turn`, the way the host issues one turn per unit, like every sibling fixture loop). The same fix cleared `add_solid_settles_the_results_3d`, `results_window_surfaces_solver_error_without_panicking_3d` and `remove_selection_mounted_publication_is_atomic_for_cascades_and_protected_referrers_3d` (all three failed on the same release or the lifecycle stall it leaves behind).
2. Unsettled add-solid and add-region laws were fixture data, not engine bugs. Both the 2D region (`x: 20, 3 x 3`) and the 3D solid (`x: 20 or 0, 3 x 3 x 0.3`, default mesh) were placed away from every support. A floating region has a singular stiffness: the 2D solve ends `Failed - 512 / 512 - Residual 9.7e-2` (PCG never converges), the 3D solve stays in "Solving loads" past 900 rounds. The laws now add a coarse, supported body: 2D `AddRegion { x: 10, y: 2.85, 2 x 2, mesh_size: 1.0 }` (fits the mounted capacity rule: 16 points, 18 triangles; the rule itself is right, `rectangle_mesh_extent` is monotone and a 3 x 3 region at size 1 genuinely needs more than 80 points / 40 triangles, so the smallest size is 1.065), 3D `AddSolid { x: 10, y: 0, 2 x 2 x 0.5, mesh_size: 1.0 }` (on the demo slab's supported footprint). Round limits 3000 (`REGION_SETTLE_ROUNDS` in 2D, 3000 in the two 3D laws) since the solve of a new mesh is paged. 2D now 8 s, 3D about 50 s each.
3. 3D `results_scene_captions_name_mode_and_factor_3d` hung. The demo example (frames, a concrete solid, `modal-count=3 buckling-count=3`) needs LDLT plus subspace iterations in a debug build that did not finish in 45 minutes. The law is about the caption of the settled modal ("Hz") and buckling ("Factor") frames, so it now runs on a three-span fixed frame cantilever (`app_with_axially_loaded_beam`, 18 free DOFs, built with `AddFrame`). Note for authors: `AddBar` creates a truss `Bar` (axial only), so a one-element or truss-only model has zero-stiffness rotations and the modal LDLT faults `ZeroPivot` ("Analysis failed", `fem3d.numerical-child-fault` with an empty detail). The law now settles in 6 s.
4. Cleaned up the previous session's probes: `PROBE job failed` in the 3D unit test and `PROBE child fault` in `🧵️session/🎞️visual-job/🧮️solver-view/🦀️.rs` (file is byte-identical to its backup again).

## Observed but not changed

- `retained job payload abandoned original pages or operation ledger` (`🔨️modules/🧵️job/📄️payload-pages-and-ledger`, `Drop for RetainedJobPayload`) aborts the whole test process ("thread local panicked on drop") whenever a results law fails with live jobs, which hides the real assertion unless run with `--nocapture`. Diagnosability issue only.
- `history_edits_end_to_end` (2D and 3D, both exes) is still 400 to 540 s. The arena is already held (`_arena = FixtureUiArena::admit()` at the head of the acceptance functions), so it is not the per-render arena birth. It is the sweep: one representative plus the census over every editable leaf, each scenario builds and closes several mounted apps. No cheap structural cause found; not changed.
- Peer-owned: `declared_verbs::every_declared_fem{2d,3d}_verb...` (hangs, other agent) and the new `pointer_stall::a_hover_flood_never_starves_the_next_command_of_its_snapshot_reads` (2D exe `editor_app_2` hangs over the 150 s cap; peer test for the command ingress work, 3D has no such test yet in the built exe).

## Changed files (roots omitted: `C:\semio\`)

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs` (`release_fixture_render`)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🔁️results-settle/🦀️.rs`
- Ticket scripts: `b1206.sh`, `native-fem-each-2026-12-06.sh`.

## Per-test counts (150 s cap)

| Target | Before (round 3) | After | Hang (over cap) |
| --- | --- | --- | --- |
| 2D editor, all exes (253 tests incl. lib) | 248 pass, 1 fail, 3 hang | 249 pass, 0 fail | 4: `history_edits_end_to_end` x2, `declared_verbs`, `pointer_stall::a_hover_flood...` (peer) |
| 3D editor, all exes (233 tests incl. lib and statik) | 224 pass, 4 fail, 4 hang | 230 pass, 0 fail | 3: `history_edits_end_to_end` x2, `declared_verbs` |

The 2D `results_settle::edit_undo_redo_add_region_sequence_settles_2d` and all five 3D laws of the task (add-solid sequence, add-solid settles, solver error, remove-selection publication, captions) pass.
