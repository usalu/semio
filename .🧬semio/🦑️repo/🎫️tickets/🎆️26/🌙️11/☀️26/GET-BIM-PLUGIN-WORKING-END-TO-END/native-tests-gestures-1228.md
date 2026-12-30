# Native test triage: BIM gestures and gestures-editing (2026-12-28)

Tree: `~/.sbct/next`. A = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.
Packages: `semio-s-artifact-bim-model-gestures-tests` (22 failures), `semio-s-artifact-bim-model-gestures-editing-tests` (4).
Module paths are below `editor::bim`.

## Test counts

Last complete run (`ntest.sh all3`, 2026-12-28): gestures-editing-tests 109 passed, 0 failed; gestures-tests 218 passed, 2 failed, 1 ignored (release benchmark).
The two failures were then changed and are **not yet run**: the utility-registry law (with the draw-section / draw-elevation product fix) and the release law. A rerun of both packages is queued (`~/.sbct/ntestg5.log`); its result is not part of this report.

## Product defects

| Defect | A person saw | Fix |
|---|---|---|
| Analytical wall line ran along a face: `(offset_left + offset_right) / 2` of two distances | Support, point, line and area loads could not be placed by clicking a wall on its axis (15 cm off, pick reach 8 cm); the 3D analysis line was shifted | `🧬️schema/💡️inferences/🦴️analytical-members`: midline is `(left - right) / 2` |
| `made_of` listed `wall-sweep`, the utility is `sweep` | Sweep on a model without materials was refused instead of bringing the default material | `✏️editor/📮️dispatch-context/🌱️starter` |
| Ridge direction of a roof preset followed the last of two equally long edges and the click winding | A shed roof could rise to the other side than the oracle says | `✏️editor/🧵️gestures/🧩️area`: angle below a half turn |
| Kept 3D camera was judged on the first paint that could tell, whatever camera it then held | A camera the author moved while the model was still computed could be reframed | `✏️editor/🧵️gestures/🦀️.rs` `stale_camera` (law added) |
| Slope spot under a roof read the floor below, since the floor's drawn area answered first (law requested by the coordinator) | The slope of a flat slab was printed where the roof was meant | `✏️editor/🧵️gestures/📏️annotate/🌀️curved` `surface_under` |
| Draw-section and draw-elevation showed nothing before the first click | No snapped pointer, unlike the other drawing tools (treated as a defect; intent unstated) | `✏️editor/🧵️gestures/🔭️views` |

## Failures

| Test | Verdict | Evidence | Change | Result |
|---|---|---|---|---|
| gestures::structure::a_click_on_a_wall_fixes_a_support_at_the_station_of_the_click | product | members printed at x=7.85 / y=0.15 for walls centred on 8 / 0 | analytical midline; law `the_analytical_line_of_a_wall_runs_through_the_middle_of_its_layers` | passed (all3) |
| gestures::structure::shift_pins_the_support_by_freeing_its_rotations | product | same | same | passed (all3) |
| gestures::structure::the_pick_reaches_eight_pixels_and_the_nearest_member_wins | product | same | same | passed (all3) |
| gestures::structure::the_first_load_creates_the_gravity_case_and_every_later_load_reuses_it | product | same | same | passed (all3) |
| gestures::structure::a_line_load_waits_for_its_second_click_and_orders_the_stations | product | same | same | passed (all3) |
| gestures::structure::escape_drops_the_kept_station_and_the_ghost_line | product | same | same | passed (all3) |
| gestures::structure::an_area_load_covers_the_whole_wall | product | same | same | passed (all3) |
| gestures::app_tests::the_wall_sweep_tool_on_a_model_without_materials_brings_the_default_material_in_the_same_undoable_row | product and test | the test armed `wall-sweep` (no such utility); `made_of` had only that name | arm `sweep`; `made_of` covers it | passed (all3) |
| gestures::app_tests::a_kept_3d_camera_that_misses_the_model_is_reframed_once_and_the_authors_own_is_kept | harness (plus the defect above) | trace: `looks=None open=true`, the background job never ran in the test | the test runs `AnalyseModel` between the paints | passed (all3) |
| gestures::typed::a_typed_point_on_the_world_and_the_section_surface_is_a_click_there_too | outdated | select refuses typed lines on purpose (`NONE_ACTIVE`, own mounted law) | section half types with `text-note` and asserts the written position (4, 3) | passed (all3) |
| gestures::typed::the_select_tool_picks_and_the_measure_tool_shows_its_length_without_writing | outdated | same | asserts the refusal; renamed to `the_select_tool_takes_no_typed_line_...` | passed (all3) |
| gestures::route::backspace_takes_the_last_vertex_back_and_escape_drops_the_route_before_it_leaves_the_tool | outdated | `GestureOwner::key` docstring: an armed drawing tool takes Backspace; `ToolSession::key` does it for every non-select tool | asserts taken and nothing written | passed (all3) |
| gestures::place::the_keys_turn_mirror_raise_and_cycle_what_the_next_click_writes | outdated | same | same | passed (all3) |
| gestures::annotate::the_anchor_index_anchors_where_the_scan_of_the_storey_anchors | test | two faces tie at a corner; the scan measured with `sqrt`, the index with `hypot` | the scan uses `hypot` | passed (all3) |
| gestures::area::every_roof_preset_follows_the_fixture | product | oracle `🧫️presets/🐍️.py` takes the ridge modulo 180 | ridge fix | passed (all3) |
| gestures::area::pressing_one_corner_and_releasing_the_opposite_one_hangs_a_rectangular_ceiling | outdated | new elements are unnamed and numbered (`naming`) | asserts empty name, "Ceiling 1" / "Unterdecke 1" | passed (all3) |
| gestures::app_tests::two_clicks_of_the_wall_tool_write_one_wall_in_one_undoable_row_through_the_mounted_app | outdated | same | finds by start point, asserts the numbered label | passed (all3) |
| gestures::app_tests::a_move_batch_follows_every_coalesced_sample_and_each_move_paints_only_the_overlay | outdated | the overlay now also prints "Height: 3.00 m" | asserts the exact length label (also in the single-move law) | passed (all3) |
| gestures::app_tests::the_shell_learns_of_a_gesture_exactly_while_it_runs | outdated | the demo has four walls and no opening | the test builds a window in the demo | passed (all3) |
| gestures::session::outlines_kept_for_picking_and_hover_give_way_when_a_stand_in_moves_or_changes | outdated | the demo has no slab | the room with one slab | passed (all3) |
| chrome::each_window_kind_gets_its_own_measures_with_stable_ids | outdated | sun study and visual style measures were added | ids added | passed (all3) |
| gestures::every_utility_of_the_registry_arms_a_tool_that_owns_a_gesture | outdated, one defect | utilities added since; most act only on an element or a clipboard | settled by reading: draw-section and draw-elevation place snapped points and ought to show the snap (product fix); fillet and match outline an existing element, paste needs a clipboard, angle, radius and diameter pick lines and curves (no point to snap). Exceptions plus positive laws (wall-profile, corner, fillet, match, angle); the law now lists all silent utilities at once | not run since the last change |
| gestures::clipboard::a_hidden_opening_and_an_opening_of_a_hidden_wall_are_not_acted_on | outdated | the demo has no opening | window built in the test | passed (all3) |
| gestures::select::a_corner_of_a_triangle_is_not_removed_and_the_author_is_told | outdated | the demo has no `slab-1` | `room_with_outlines()` | passed (all3) |
| gestures::select::a_dragged_slab_edge_ends_where_kurbo_translates_it | outdated | same | same | passed (all3) |
| gestures::select::every_gesture_of_the_table_answers_what_the_table_says | outdated fixture | cases lack `hidden`, which the runner requires | `"hidden": []` in `🎯️select/🧪️tests/🔬️unit/🔣️.json` | passed (all3) |

## Appeared during the run (not in the original list)

| Test | Verdict | Change | Result |
|---|---|---|---|
| gestures::a_release_that_did_not_move_is_nothing_to_every_utility_that_acts_on_the_press (added by another agent) | test (the latency agent also handles this law; check for overlap) | the two rigs mint different ids (`wall-op3-0` / `wall-op2-0`); the release is now compared with the model before it | not run since the last change |

## Spot laws requested by the coordinator (`📏️annotate/🧪️tests/🔬️unit`)

All three passed (all3).

`a_slope_or_elevation_spot_in_the_middle_of_a_floor_reads_that_floor`, `under_a_roof_the_slope_reads_the_roof_and_the_elevation_the_floor` (showed the `surface_under` defect), `a_spot_inside_a_hole_of_the_slab_or_over_a_hidden_slab_finds_no_floor`.

## Observations, not changed

- While a drawing tool is armed, Delete with an empty selection argument goes through `run_key(Back)` and is taken, so it deletes nothing (same rule as Backspace).
- Angle, radius and diameter dimensions highlight nothing on hover before the first pick.
