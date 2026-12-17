# 🔭️ ws33: the adaptive loop stalls at "Pending 50000 / 50000" (2026-12-15)

## Root cause
- 50000 is not a turn budget. It is `mesh.maxElements` (the readout is the stale mesh progress `done / total`; stages after the mesh do not update it).
- The bundled demo has point supports and point loads. They are stress singularities: the error indicator there never converges. The mesher's singularity ramp took its local size from the already refined size field, so every adaptive pass compounded it. Cold history of the demo: 26, 335, 46 788, 50 000 elements.
- Turn cost per pass grows with the square of the element count (mounted pipeline, per solved source): the stiffness build costs about 0.83 · N² turns (1.0 M turns at 1 099 elements, 12.5 M at 3 976, over 185 M at 14 113). A 46 788 element pass needs hours of turns. Nothing hung and nothing ran out: a pass of the document budget is unaffordable and shows no progress.
- No exhaustion path exists in the product: the host turn fuel only yields. In the native fixture the 100 M fuel stock of `OriginalNumericalFixture::new` ran out, after which every turn made no progress (a harness artefact; `drive_adaptive` now uses `with_stock`).

## Fix
1. Singularity-aware adaptivity (analyses `🪜️adaptive`): `adaptive_decision_away` / `adaptive_size_points_away` / `error_away` take the singular points the mesher found (point loads, point supports, re-entrant corners; `NaN` coordinate = free axis, so a footprint point is a vertical line in 3D). Elements within `SINGULAR_REACH` (2) of their own mean edge of such a point
   - drop out of the error measure (the target is compared with the error away from the singularities), and
   - ask for the size they have (held), so the loop neither refines nor coarsens there.
   Singularity refinement of the mesher (the user's existing `FemSingularitySettings`: mode, size ratio, radius, corner angle) acts on the first pass only; later passes only detect (`region_mesh_controls_refined`, `solid_mesh_controls_refined`). No new schema was needed.
2. Safety net `pass_element_budget` (`PASS_ELEMENT_SLACK` 4): a pass is cut at four times what its size demands predict (`predicted_elements`), never above the document budget. Measured demand to mesh ratio on the smooth L plate: 2.7 (the cut never binds there). The cut is not a truncation: `AdaptiveProblem.truncated` means the document budget (2D: `pass_element_budget(points) >= budget`, 3D: `SolidPlan.document_bound`).
3. Mounted 2D `SESSION_ADAPTIVE_ELEMENT_LIMIT` = 1 500 (provisional until the linear assembly of ws35 lands; re-derive from the new turns per element). Reaching it ends the loop with the labelled stop `MaxElements` ("Element budget reached" / "Elementbudget erreicht").
   Measured model: 0.83 · N² turns per source for the stiffness build; the L plate solve took 24 k turns at 1 099 and 172 k at 3 976 elements.

Demo result (cold loop, target 10 %): 26, 144, 589, 5 793 elements, error away from the singularities 59.7, 43.4, 23.8, 9.2 percent, stop `Converged`. Mounted, target 25 %: converges at 589 elements. Target 1 % with 3 passes ends at the pass limit or the element limit (17 s native).

## Files
- `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🪜️adaptive/🦀️.rs`
- 2D engine: `◻️2d/⚙️engine/◻️2d/🕸️meshing/🦀️.rs`, `🪜️adaptive/🦀️.rs`; 2D session: `🧵️session/🔁️mounted-state-step`, `🪪️session-constants-and-owner-catalog`, `🦀️.rs`
- 3D engine: `🧊️3d/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs`, `🪜️adaptive/🦀️.rs`; 3D session: `🎞️visual-job/🪜️solve-step/🍓️staged-step/🪜️adaptive-stages`
- Tests: `◻️2d/⚙️engine/◻️2d/🪜️adaptive/🧪️tests/🔬️unit`, `🧵️session/🧪️tests/🔬️unit` (`drive_adaptive` with `with_stock`, `turns`), `🧊️3d/⚙️engine/🧊️3d/🪜️adaptive/🧪️tests/🔬️unit`

## Tests (release)
- 2D engine (`semio-s-artifact-fem-2d-engine`, lane m2): 80 of 80, among them `a_pass_is_budgeted_by_its_demand_and_a_smooth_problem_is_never_cut`, `the_demo_loop_ends_inside_its_pass_limit_...`, `the_demo_converges_without_pouring_elements_into_its_point_singularities`.
- 2D session (`semio-s-artifact-fem-2d-editor-session`): 60 passed, 1 ignored, 1 skipped (`the_mounted_static_pipeline_scales_linearly_with_the_element_count` belongs to ws35 and was still running). New: `the_mounted_demo_loop_finishes_every_pass_inside_the_pass_budget_and_reports_its_history`, `the_mounted_demo_loop_converges_away_from_its_singularities`.
- 3D engine (`semio-s-artifact-fem-3d-engine`, lane m3, release): 92 passed, 2 ignored, among them `the_pass_cut_thins_one_pass_without_declaring_the_mesh_truncated` and `a_footprint_singularity_is_a_vertical_line_outside_the_error_measure`.
- 3D visual-job adaptive set (`semio-s-artifact-fem-3d-editor-visual-job`, `-- adaptive`, lane m3, release): 10 of 10.
- The pass cut only applies to whole-mesh demands (at least `PASS_MINIMUM_DEMANDS` = 16 points with a radius): a single local size control stays under the document budget (the 3D layer test needs this).

## Open
- The quadratic stiffness build is ws35's. After it lands, re-derive `SESSION_ADAPTIVE_ELEMENT_LIMIT`.
- The 3D mounted session has no element limit (no turn measurements for it yet); it has the pass cut and the singularity handling.
- The progress readout keeps the mesh count during assembly and solve; not changed here.

## Follow-up 1: stage readout (2D and 3D) - written, NOT yet run
- 2D: `FemProgressStage` on the live visual (`🧱️model/🎨️visual-state-and-quality`), set by `MountedState::sync_progress_stage` after every turn from the stage cursor (`🧵️session/🔁️mounted-state-step`). Counts show for meshing, solving (live PCG iteration and cap), recovering, estimating and eigen; model build, assembly, loads and stiffness show the stage name only, so the stale mesh count is gone. The caption is built by `progress_readout` in `📊️results/🦀️.rs` ("Solving iteration 171 / 10000", "Estimating error 512 / 3000"); 12 en/de labels in `🗣️terminology` (no default language). Tests: `progress_readout` en/de unit test and `the_readout_changes_stage_across_a_pass_and_never_keeps_the_count_of_the_stage_before` (session, `drive_adaptive` now returns `readouts`). The last build ran 3 of 4 tests green; the counting-stage fix after it has not been compiled.
- 3D: stage names split into assembly, stiffness, estimating, refining (3 new en/de labels); test `the_readout_stage_follows_the_stage_cursor_across_a_pass` (visual-job adaptive tests). Open: the 3D caption has no counters (the live session returns the stage as a string).

## Follow-up 2: reach and growth as mesh settings - written; only the 2D engine suite has run (82 of 82)
- Both live in `FemAdaptiveSettings` (the `adaptive` record; 3D reuses it): `singularReach` default 2, range [0.5, 10]; `passGrowth` default 4, range [1, 64]; `violation()` refuses non-finite and out-of-range values with the existing labelled `fem2d.mesh.invalid` / `fem3d.mesh.invalid`.
- Schema JSON (2D and 3D), 2D structure rs, SQLite snapshot (`.sql`, `.ts`, `.rs`, two new float columns each, fixtures by hand), demo DSL (`singular-reach=2 pass-growth=4`), `set-mesh-settings` (2D and 3D; panel names `adaptive.singularReach`, `adaptive.passGrowth`), mesh panel (model, specs "Range [0.5, 10]. Default 2." and "Range [1, 64]. Default 4.", rows, en/de labels), play-app action args. Engine: `AdaptiveSettings.singular_reach` and `pass_growth`; `near_singularity`, `error_away`, `pass_element_budget` take them; the constants are defaults only.
- Tests: 2D engine `the_singular_reach_setting_decides_how_much_of_the_mesh_is_left_out_of_the_error`, `the_pass_growth_setting_cuts_the_pass_mesh` (run, green); 3D engine `the_singular_reach_and_pass_growth_settings_take_effect_in_3d`; command range-error tests and panel tests (2D and 3D): not run.

## To verify
Lanes m2 and m3 were held by other agents for hours, so the suites after the 2D engine did not start. `ws33c-run-all.sh` (ticket folder) runs, in order: 2D model, io, commands, panels, editor; the 2D session (`--skip scales_linearly`); the app-surface; the 3D model, io, commands, panels, engine; the 3D visual-job `adaptive` set. It was queued and logs to `🗑️generated/ws33c-logs`. The results-window crate (readout unit test) is not in it: run `semio-s-artifact-fem-2d-editor-results-window` (or the crate that holds `📊️results`) as well. Possible fallout: golden bytes or column counts of the SQLite document row.

## Update 2026-12-15 (afternoon): element limit, 3D findings, verification state
- `SESSION_ADAPTIVE_ELEMENT_LIMIT` re-derived (ws35 landed): pass turn budget 20 000 000 over 200 turns per element and source (measured 108 / 125 / 165 at 1 005 / 4 151 / 16 852 elements) and 4 budgeted sources = 25 000 elements; constants `SESSION_ADAPTIVE_PASS_TURNS`, `SESSION_ADAPTIVE_TURNS_PER_ELEMENT`, `SESSION_ADAPTIVE_BUDGETED_SOURCES`; test `the_adaptive_element_limit_is_derived_from_the_turn_budget_and_admits_the_demo_target` (5 793 demo elements fit).
- Fixed: `AdaptiveProblem.singular` in the analyses accuracy tests; the 2D readout test now asserts the last Estimating reading; the 3D readout test now asserts meshing < assembly < stiffness < statics < validation before refining (the estimate finishes inside one turn and is never sampled); `progress_stage` in the two 2D model-window test literals.
- 3D findings (fork, green in the 3D engine: 95 passed): footprint triangles were budgeted against the full `maxElements` (68 544 tets in the browser run); `footprint_budget` caps the footprint at its share of the tet budget (share now proportional to the authored prisms of each solid, after the house interface test `ground_slab/raft` fell from 1858 to 781 shared nodes under an equal split). The error rise 25.8 to 28.1 percent came from a singularity zone that shrank with the local element size; `singular_zones`/`in_singular_zone` fix the zone radius at `singular_reach` times the mean edge of the element next to the point on the first pass. History refresh: `request_ui_refresh` per decision (2D) and `Fem3dAdaptivePasses::take_fresh_pass` (3D). Measured 3D demo loop: 26.8 s native (browser run was 346 s).
- Verification state: the full chains `ws33f-run-2d.sh` and `ws33f-run-3d.sh` (ticket folder) run crate by crate and log to `🗑️generated/ws33f`. Green so far: 2D model 7/7 suites, 3D model 6/6 suites. Not yet green or not yet run: 2D io and 3D io (compile errors caused by my own lane pruning while they built: rerun), 2D and 3D editor-commands, panels, results-window, 2D session, app-surface, 3D visual-job adaptive. Disk: duplicates pruned (m3 -15 GB, m2 -10 GB); pruning forced a rebuild of about 600 crates in both lanes. Delete lane m2 once the chains finish (keep m3). Other agents' in-flight direct-solver work in the session crates (`mounted-state-step`, `eigen-stages`) broke compiles intermittently; the 3D envelope test `the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope` fails (mounted 2826 vs cold 2853 tets) since the 3D direct static solver landed.

## Final (in progress, 2026-12-15 18:25)
- Chains `ws33f-run-2d.sh` (lane m2) and `ws33f-run-3d.sh` (lane m3) are still running; each crate takes about 30 to 60 minutes to compile because both lanes were rebuilt (about 600 crates) after the prune. Logs: `🗑️generated/ws33f`.
- Done in the chain: 2D model 7/7 suites, 3D model 6/6 suites, 2D editor-commands and 3D editor-commands compiled (0 tests in the 2D commands crate, 3D commands green in the log so far without failures). 2D panels and 3D panels were compiling.
- Not yet run: 2D io and 3D io (rerun after the chains), 2D results-window, engine, session, app-surface; 3D engine, visual-job adaptive set.
- Known red, owned by ws38: `the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope` (mounted 2826 vs cold 2853 tets); not fixed here.
- Cleanup (generated folders ws33b, ws33c-logs, ws33d, ws33f, ws33g; lane m2) is deferred until the chains finish.

### 3D chain result (2026-12-15 ~20:10, lane m3)
- 3D model, io, editor-commands, editor-panels, engine (96 passed, 2 ignored): green.
- 3D visual-job adaptive set: 12 / 12 passed, including `the_mounted_loop_honours_the_element_budget`, `every_finished_pass_is_announced_as_it_joins_the_history`, `the_readout_stage_follows_the_stage_cursor_across_a_pass` and `the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope` (green again after ws38).
- The 2D chain was stopped at the panels (disk at 5.5 G); its suites run in the final native verification.
