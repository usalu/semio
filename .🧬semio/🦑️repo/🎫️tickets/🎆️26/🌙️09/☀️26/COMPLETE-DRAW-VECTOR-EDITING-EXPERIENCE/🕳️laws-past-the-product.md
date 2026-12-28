# 🕳️ Laws that pass past the product

Read-only audit of draw's editor tests by agent ae983848489086dcf (27.12., 18:06): by script plus about 30 bodies read, so every row needs its own check.

READ-ONLY AUDIT of draw editor Rust tests. No builds, no source edits. Caveat: I wrote scratch files (see end).

BASE PATHS
Tree: /Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/   (paths below are relative to this)
1-any: /Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/   (rows marked "1any:")
Line numbers are the `fn` line.

COUNTS
- Test functions: 463 total = 449 in the editor tree (283 `#[test]` + 164 `#[semio_framework_async_macros::async_test]` + 1 one-liner `#[test]fn` + ~1 extra match, I did not resolve the exact off-by-one) + 14 in 1-any. Test attributes were matched as `^\s*#\[(test|semio_framework_async_macros::async_test|tokio::test)\]`. Note: a plain `#\[test\]` grep misses the 164 async_test laws.
- Really read: helpers (unit harness, prelude, `settled`, `drawing_app`, `inline_selection_app`, `meta_with_utility`), manifest utility list, the utility-action-policy schema, and ~30 test bodies in full or in part (delete-selection, pointer-laws, command-laws, gesture-operation-owner heads, text-edit, canvas-tool sections, region-job, export, panel, import, width/admit/measure). The rest was classified by a scripted scan of each test body (app-dispatch tokens vs. DrawingSession/handler tokens, plus `selectMarquee` literal), not read line by line.
- A (through the app/shell): ~140 (tree). 1-any: 0.
- B (one session/state reused across steps, or handler/owner called in sequence): 78 (75 B-only + 3 that are also C).
- C (undeclared utility `selectMarquee`): 6 (3 also B). The manifest declares 21 utilities (manifest/🦀️.rs:827-847, and the policy schema enum); `selectMarquee` is not one of them. It only appears in DRAWING_UTILITY_IDS (schema/🦀️.rs:247).
- D (pure geometry/parsing): not separable by my scan. 1-any has 6 D-like tests. In the tree, ~236 tests have no app or session token. Sampled ones (export, panel, import-image, edit-selection shared-case loops) are direct planner/validator/store calls on fresh state, not session reuse. Those are NOT B by your definition, but they are not pure D either. I did not decide them individually.

SPECIAL CASES
- Held arrow keys: the nudge tests on the session (nudge-selection :122, :111, :93) have app-driven counterparts: utility-laws.rs:302 `a_held_arrow_key_paints_its_steps_and_commits_them_as_one_edit`, :379, and window-laws.rs:137. So that user function is A-covered now.
- Pure helpers on the session that are NOT B: TracePointerJob queries (canvas-tool :14, :37, :114, :145, :176, :675, :690, :716, :733, :760, :779) are single direct calls on fresh state. command-laws :135 creates a fresh session per payload. Not counted as B.
- Gesture-owner tests (gesture-operation-owner) drive the owner/registry directly. The product does keep the owner's session across pointer events of one gesture, so "B within one gesture" may be legitimate. I did not verify the owner code (gesture-owners/🦀️.rs). The cross-command reuse (one session across different commands) is what the task targets.

TABLE. Tests WITHOUT an A counterpart first. "partial" = A test covers a neighbour only.

NOT (no A test for this user function):
| test | file:line | claims | A counterpart |
| lasso_samples_yield_and_select_the_polygon_instead_of_its_rectangle | 🧪️tests/🔬️canvas-tool/🦀️.rs:49 | lasso select | NOT |
| a_shape_drag_without_extent_in_one_direction_creates_nothing | canvas-tool :188 | shape drag, zero extent | NOT |
| a_pen_drag_pulls_symmetric_handles_and_the_first_anchor_closes_the_path | canvas-tool :227 | pen handles, close | NOT |
| backspace_drops_one_pen_anchor_and_escape_drops_the_draft | canvas-tool :241 | pen backspace | partial: gesture-laws:692 (escape only) |
| a_pen_press_on_a_selected_open_end_continues_that_path | canvas-tool :255 | pen continue | NOT |
| the_pen_over_a_selected_path_adds_removes_and_converts_anchors | canvas-tool :271 | pen anchors | NOT |
| the_pen_reaches_arcs_closing_edges_and_every_selected_path | canvas-tool :293 | pen targets | NOT |
| pointing_at_the_first_anchor_of_a_draft_shows_the_close_marker | canvas-tool :311 | pen close marker | NOT |
| a_pen_draft_outlives_the_removal_of_the_path_it_continued | canvas-tool :334 | pen draft vs removed path | NOT |
| cancelled_direct_drag_and_subthreshold_click_do_not_mutate | canvas-tool :406 | direct-drag cancel, click | partial: gesture-laws:720 (publish only on release) |
| a_running_drag_goes_on_with_what_another_author_left_within_reach | canvas-tool :456 | running drag rebase | partial: rerun-laws:83 (finished drag only) |
| the_snap_modifier_shears_side_handles_and_otherwise_only_suspends_snapping | canvas-tool :567 | snap modifier | NOT |
| repeated_pen_and_polygon_drafts_keep_distinct_layers_and_transactions | canvas-tool :615 | repeated pen/polygon | partial: gesture-laws:818 (rect only) |
| selected_handle_previews_are_ephemeral_and_release_one_parametric_leaf | canvas-tool :634 | handle preview | NOT |
| a_finished_trace_commits_one_trace_layer_of_its_source_and_no_source_commits_nothing | canvas-tool :819 | trace | NOT |
| an_abandoned_trace_continuation_is_a_named_fault_not_a_silent_nothing | canvas-tool :836 | trace fault | NOT |
| shift_and_alt_drags_draw_into_the_fixture_box | canvas-tool :946 | shift/alt box | NOT |
| a_clicked_or_escaped_pencil_commits_nothing | canvas-tool :987 | pencil click/escape | NOT |
| pencil_ends_snap_to_objects_unless_ctrl_is_held | canvas-tool :1002 | pencil snap | NOT |
| freehand_tools_stay_active_after_every_stroke | canvas-tool :1017 | tool stays active | NOT |
| a_shared_gesture_is_bounded_and_a_drag_shares_only_its_matrix | canvas-tool :1057 | gesture bounds | NOT |
| a_finger_presses_with_the_wider_radius_of_the_shared_fixture | canvas-tool :1080 | touch radius | NOT |
| space_moves_the_shape_being_drawn_and_releasing_it_resizes_again | canvas-tool :1107 | space move | NOT |
| canvas_crop_drags_stay_ephemeral_and_commit_one_edit | 🧪️tests/🔬️crop-canvas/🦀️.rs:28 | crop drag | NOT |
| escape_and_an_untouched_crop_publish_nothing | crop-canvas :50 | crop escape | NOT |
| brush_width_follows_pen_pressure_and_falls_back_to_speed_for_a_mouse | 🧪️tests/🔬️freehand/🦀️.rs:53 | brush pressure | NOT |
| eraser_leaves_no_layer_and_asks_for_one_erase_whatever_the_pressure | freehand :67 | eraser | NOT |
| escape_drops_a_brush_stroke_without_a_trace | freehand :84 | brush escape | NOT |
| a_moved_layer_snaps_and_the_suspending_modifier_releases_it | 🧪️tests/🔬️snapping/🦀️.rs:103 | snap on move | NOT |
| a_resized_edge_snaps_to_a_neighbour | snapping :118 | snap on resize | NOT |
| a_dragged_node_snaps_to_an_anchor_position | snapping :137 | snap node | NOT |
| a_shape_press_snaps_unless_ctrl_or_meta_is_held | snapping :151 | snap shape press | NOT |
| a_pointer_move_carries_the_suspending_modifier_to_the_session | snapping :162 | snap modifier on move | NOT |
| gesture_preview_is_none_while_idle | 🧪️tests/🔬️unit-2/👆️pointer-laws/🦀️.rs:11 | idle preview | NOT |
| gesture_preview_is_a_pure_read_never_mutating_the_tool_context | pointer-laws :61 | preview read-only | NOT |
| a_batched_move_drives_the_gesture_to_its_last_sample | pointer-laws :99 | batched samples | NOT |
| pointer_down_tool_inputs_settle_in_one_microstep (also C) | 🧪️tests/🔬️canvas-tool/🦀️.rs:323 | pointer-down microsteps | NOT |
| 10 gesture-owner laws: drawing_gesture_maximum_plus_one_returns_the_exact_owner (gesture-operation-owner/🦀️.rs:52), drawing_gesture_stale_generation_and_aba_are_exact (:76), drawing_gesture_interrupted_and_repeated_close_is_terminal_empty (:105), drawing_gesture_owner_closes_under_the_framework_page_grant (:122), drawing_preview_drops_a_resting_gesture_while_a_live_one_outlives_another_authors_change (:162), mounted_vector_gesture_preview_requires_all_captured_full_width_source_lanes (:189), drawing_gesture_admission_retires_the_retiring_owner_in_its_residue_class (:228), drawing_gesture_maintenance_retires_a_cancelled_owner_promptly (:252), drawing_gesture_only_a_hover_of_an_older_revision_is_superseded (:294), drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring (:314) | gesture owner lifecycle (direct owner calls) | partial, shell-level only: gesture-laws.rs:527, :557 |
| Text tool, Enter opens text in place (1any: text-edit/🧪️tests/🦀️.rs:120, fn enter_on_a_selected_text_opens_it_in_place) | text-edit | NOT |
| Text tool, refuses a draft it cannot lay out (1any text-edit:144) | text-edit | NOT |
| Text tool, commit beyond limit refused (1any text-edit:154) | text-edit | NOT |
| a_measuring_drag_keeps_its_line_and_writes_nothing_and_the_next_press_clears_it (1any: 📏️measure-tool/🧪️tests/🔬️unit/🦀️.rs:5) | measure tool | NOT |
| delete_follows_the_armed_utility (C) | 🎮️commands/✂️delete-selection/🧪️tests/🔬️unit/🦀️.rs:79 | delete per armed utility | partial: node-laws.rs:237 (node delete only) |
| text_edit_commits_match_the_shared_corpus (1any:52) | text-edit | text commit | partial: gesture-laws:1058 |
| a_double_click_on_a_selected_path_opens_its_nodes (1any text-edit:133, also C) | double-click nodes | partial: selection-laws.rs:305 (group depth) |

NOT-list ends here. Now the rest (have A counterparts):
| test | file:line | claims | A counterpart |
| the_first_press_after_a_pencil_stroke_is_as_quick_as_the_next (C, app-driven) | 🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs:354 | pencil press | five_hundred_pencil_strokes (:391), a_long_pencil_stroke (:457) |
| a_press_sent_again_falls_away_behind_newer_input (C, app-driven) | gesture-laws :573 | stale press | partial: :557 |
| set_active_example_resolves_the_registered_catalogue (B, same session in a loop) | 🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs:345 | example load | archive-load.rs:57 demo_example_load... |
| pointer-laws :30 gesture_preview_reflects_live_shape_drag_and_clears_on_commit | unit-2/👆️pointer-laws:30 | shape drag preview | gesture-laws.rs:604 |
| pointer-laws :72 two_gestures_are_two_transactions_and_a_cancel_is_zero_trace | unit-2/👆️pointer-laws:72 | two transactions | partial: gesture-laws.rs:818 |
| pointer-laws :128 a_cancelled_release_commits_nothing_and_leaves_the_gesture_idle (B+C) | unit-2/👆️pointer-laws:128 | cancel | partial: gesture-laws.rs:692 |
| canvas-tool remote-text: a_composed_text_keeps_its_draft_and_commits_onto_the_changed_drawing (🧪️tests/🔬️canvas-tool/🔤️remote-text/🦀️.rs:6) | composed text | partial: gesture-laws.rs:1058, :1073 |
| nudge: one_nudge_is_one_tool_transaction_of_one_relative_leaf (:77) | nudge transaction | utility-laws.rs:302 |
| nudge: a_node_nudge_drags_the_selected_points_and_rebinds_them (:93) | node nudge | unit-2/🔷️node-laws.rs:69 |
| nudge: eight_back_to_back_nudges_move_the_selection_by_eight_steps (:111) | repeated nudges | 🪟️window-laws.rs:137 |
| nudge: a_held_press_writes_one_change_of_the_whole_distance (:122) | held press | utility-laws.rs:302, :379 |
| text: dragging_the_text_tool_opens_a_box_without_a_document_edit (1any:104) | text box | gesture-laws.rs:1073 |
| text: clicking_the_text_tool_first_asks_what_was_hit (1any:113) | text click | gesture-laws.rs:1058 |
| Pen draft commit (canvas-tool :199, a_pen_draft_commits_one_path_layer_as_one_transaction) | pen draft commit | gesture-laws.rs:641 |
| Escape on draft (canvas-tool :241 neighbour) | — | gesture-laws.rs:692 |
| Direct drag preview then commit (canvas-tool :374) | direct drag | gesture-laws.rs:720 |
| Alt during move copies (canvas-tool :527) | alt copy | selection-laws.rs:346 |
| Mod drag shears side handle (canvas-tool :542) | shear | rerun-laws.rs:217 (via skew helper) |
| Shape drags commit primitive (canvas-tool :885) | shape ellipse/line | gesture-laws.rs:962, :975 |
| Empty node press starts marquee (canvas-tool :748) | node marquee | unit-2/🔷️node-laws.rs:265 |
| Repeated pen snap = node/pen tools (none extra) | — | — |
Note: remaining A-covered rows: nudge :30, :45, :57, :65 are NOT (see list above).

WHAT I DID NOT READ OR DECIDE
- I did not read the 236 tree tests without app/session tokens. They are D-or-direct-planner, not decided.
- I did not check the gesture-owner production code against the owner-level laws.
- I did not decide whether the within-gesture B tests reflect product behaviour.
- Test-function count for the 1-any folder assumes the 4 test folders there are the only test code.
- Out of scope, not read: the 🔖️1 standards folder's own mutate-drawing-* tests.

## Laws through the app (a9ff, 27.12., 19:11)

`✏️editor/🧪️tests/🔬️unit/🚪️reach-laws/🦀️.rs`, in the gesture test crate (`test-gesture`, filter `reach_laws`). Each command is dispatched on its own, the host's answers (`SetActiveUtility`, `erasePaths`, trace continuation) are relayed, the outcome is read from the document. Parsed only; neither type-checked nor run. Predictions by reading:

| law | expected | how sure |
| --- | --- | --- |
| first brush stroke, lighter pressure thinner | green | fair |
| eraser changes the path under it | green | fair |
| pencil snaps unless Ctrl, stays armed | green | unsure: needs the mounted snap index |
| shape drags with Shift and Alt (fixture table) | green | fair |
| Space moves the shape being drawn | green | fair |
| move and resize snap unless Ctrl | green | unsure: same index |
| dragged node snaps | green | unsure: same index |
| lasso, one move per point | green | fair |
| lasso, moves batched | green | corrected after a063d221413bc7332: `advance_lasso_move` in the gesture owner takes every batched sample before the move handler; the host's lane still drops to the newest sample for `selectLasso` on overflow, which this law does not reach |
| crop commits the fixture frame, Escape keeps it | green | fair |
| pen continues, closes, takes back an anchor | green | fair |
| pen adds, removes, converts anchors | green | fair |
| Enter opens a selected text, commit, refusal | green | fair |
| trace press adds one layer | green | unsure |
| double click on a selected path arms Edit Nodes | red | the code arms nothing from Select |
| measure tool can be chosen | red | not declared in the manifest |

Not covered here: freehand Escape, touch radius, gesture-owner lifecycle, delete per armed utility, move and marquee selection (with a063d221413bc7332).
