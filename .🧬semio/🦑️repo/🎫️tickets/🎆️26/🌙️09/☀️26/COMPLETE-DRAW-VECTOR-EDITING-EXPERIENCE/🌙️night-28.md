# Night of 27 to 28 December: draw laws on the new gesture test program (a1a6)

State compiled: overlay of the live tree as of 00:14 on 28 December, plus stage-only cures of the other machine's half changes.
Saved as last known good: `semio-draw-backup-2026-12-23/tree-overlay-0018` with `stage-overlay-0018`. Profile: dev, opt-level 0.
Not in this program: `made-is-selected`, `escape-keeps-the-draft` (applied after the link).
Session, scene-paint and paint programs: not run (not built).

## 47 green, 23 red, 0 without verdict

| Red law | First line of the reason |
|---|---|
| `a_hover_move_admitted_while_the_commit_settles_ends_and_the_next_gesture_commits` | units 2 pressed false: the follow-up never ended: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0,  |
| `a_press_admitted_after_an_inspector_fill_edit_ends_and_the_next_gesture_commits` | turns 2: the press never ended: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0  |
| `a_press_sent_again_falls_away_behind_newer_input` | assertion `left == right` failed: tool left: ["Target"] |
| `a_press_whose_scene_never_comes_ends_and_frees_the_queue` | the press still waits: op 256 'canvasPointerDown' Publishing page=false/false s=false rej=false/false cancel=false term=true sem=false out=false res=false fc=false prod=f |
| `five_hundred_pencil_strokes_keep_live_memory_growth_constant` | registered Drawing geometry failed: Painted scene cache count limit exceeded |
| `gestures_admitted_while_the_previous_drain_and_refresh_run_all_end_through_the_shard_turns` | assertion `left == right` failed: gap None: both gestures commit left: 0 |
| `the_first_press_after_a_pencil_stroke_is_as_quick_as_the_next` | second press: the counters count: units=45 store=18 ephemeral=0 page=12 retirement=1 worker=1 latestWins=13 idle=0 admissions=0 emptyAdmissions=0 walks=12296 emptyWalks=9 |
| `a_first_brush_stroke_draws_one_outline_and_a_lighter_one_is_thinner` | [12.0, 12.0] |
| `a_pencil_stroke_snaps_to_objects_unless_ctrl_is_held_and_the_pencil_stays` | stroke 2: [102.0, 101.0] is not [100.0, 100.0] |
| `every_tool_is_declared_offered_and_known_alike` | assertion `left == right` failed: declared tools and the tools the editor knows left: {"brush", "editNodes", "eraser", "eyedropper", "pen", "pencil", "selectDirect", "sel |
| `every_value_a_panel_writes_is_read_again` | written and read by nobody: [ |
| `everything_offered_is_declared_and_has_a_mounted_handler` | { |
| `a_frame_with_ctrl_reaches_through_groups_as_a_click_does` | assertion `left == right` failed: ctrl=false left: [] |
| `a_held_colour_or_stroke_width_paints_without_writing_and_releases_as_one_edit` | patchLayers: OriginalTurnFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Faul |
| `a_held_opacity_paints_without_writing_and_releases_as_one_edit` | patchLayers: OriginalTurnFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Faul |
| `a_lasso_takes_what_lies_wholly_inside_and_its_selection_outlives_the_tool` | assertion failed: !lasso(&mut app, &lassoing, &around(-230.0, -100.0), false).await |
| `armed_canvas_utilities_retire_gestures_after_document_actions` | assertion `left == right` failed left: Array [Number(1.0), Number(0.0), Number(0.0), Number(1.0), Number(30.0), Number(20.0)] |
| `edit_fill_changes_the_fill_as_one_undoable_edit` | assertion `left == right` failed: command did not produce the expected snapshot left: Some(LinearGradient { x1: 0.0, y1: 48.0, x2: 128.0, y2: 48.0, stops: [GradientStop { |
| `every_declared_tool_does_something_with_one_drag` | editNodes: a drag does nothing |
| `initial_canvas_utility_is_explicit_in_the_manifest` | assertion `left != right` failed left: "selectDirect" |
| `marquee_select_covers_contained_layer_only` | paged list index out of bounds |
| `no_two_controls_of_the_editor_and_the_shell_share_a_chord` | assertion `left == right` failed: apple: false left: [ShortcutConflict { chord: "ctrl+b", first: "editSelection:operation=toggleBold", second: "ui.shell.panelAnchor.topLe |
| `the_menu_combines_two_selected_shapes_as_one_edit` | [ContextMenuItemSpec { id: "copy", label: Some("Copy"), icon: Some("copy"), color: None, shortcut: None, disabled: None, reason: None, separator: None, checked: None, des |

Memory law: RED after stroke 130: "registered Drawing geometry failed: Painted scene cache count limit exceeded"; per stroke about 100 kB up to there.

## Without verdict


## Green

- `a_long_pencil_stroke_keeps_the_document_alive`
- `a_press_on_a_shape_selects_it_before_and_after_its_scene_is_ready`
- `a_press_under_a_newer_scene_asks_again`
- `a_shape_drawn_behind_an_unanswered_hover_lands`
- `an_older_hit_test_cannot_take_the_scene_from_a_newer_revision`
- `canvas_escape_cancels_draft_without_committing`
- `direct_drag_projects_without_editing_and_publishes_only_on_release`
- `eyedropper_applies_the_sampled_style_to_the_selection_in_one_publication`
- `pen_draft_commits_path_layer_on_enter`
- `repeated_shape_rect_gestures_from_fresh_published_views_commit_distinct_layers_and_reset_twice`
- `shape_ellipse_drag_commits_one_ellipse_layer_and_requests_utility_reset`
- `shape_line_drag_commits_one_line_layer_and_requests_utility_reset`
- `shape_rect_drag_commits_one_layer_and_requests_utility_reset`
- `text_tool_drag_opens_a_box_through_the_window_lane`
- `text_tool_places_then_reopens_a_text_on_click`
- `typed_text_outlives_a_removed_or_locked_target`
- `a_cropped_picture_commits_the_fixture_frame_and_escape_leaves_it_alone`
- `a_double_click_on_a_selected_path_arms_edit_nodes`
- `a_dragged_node_snaps_to_an_anchor_of_another_layer`
- `a_lasso_selects_what_it_encloses_however_the_host_batches_the_moves`
- `a_moved_and_a_resized_layer_snap_to_a_neighbour_unless_ctrl_is_held`
- `a_trace_press_on_a_picture_adds_one_layer`
- `an_eraser_stroke_changes_the_path_under_it`
- `enter_opens_a_selected_text_commits_it_and_a_refused_value_keeps_the_field`
- `shape_drags_with_shift_and_alt_draw_the_fixture_box`
- `space_moves_the_shape_being_drawn_and_releasing_it_resizes_again`
- `the_pen_adds_removes_and_converts_anchors_of_the_selected_path`
- `the_pen_continues_closes_and_takes_back_an_anchor`
- `a_held_arrow_key_paints_its_steps_and_commits_them_as_one_edit`
- `a_held_press_lands_after_an_undo_and_leaves_a_locked_layer`
- `add_layer_undo_round_trip_through_wrapper`
- `an_open_pen_draft_keeps_delete_and_the_arrow_keys_from_the_selection`
- `armed_canvas_utilities_keep_declared_document_actions_available`
- `arrangement_and_tool_shortcuts_are_bound_with_their_arguments`
- `delete_layer_undoes_as_one_edit_and_ignores_an_unknown_id`
- `delete_selection_is_a_document_command_and_no_id_is_both_command_and_action`
- `initial_utility_maps_preserve_clears_in_owned_and_serde_guest_contexts`
- `initial_window_utility_decisions_follow_the_neutral_contract`
- `path_join_conversion_position_and_translation_each_undo_as_one_edit`
- `set_camera_writes_runtime_and_emits_no_operations`
- `set_camera_zoom_updates_zoom_and_keeps_pan_via_runtime`
- `shape_conversion_restores_the_primitive_with_one_undo`
- `snapping_toggles_flip_without_touching_the_document`
- `strokes_interaction_domain_enumerates_document_layers_on_the_canvas_window`
- `the_arrow_keys_and_delete_act_on_the_selection_under_every_tool`
- `the_commands_of_a_held_press_add_up_when_the_app_runs_each_on_its_own`
- `utility_registry_declares_all_canvas_utilities_scoped_to_the_window`

**The small gap against `press-waits-and-asks-again` (in the tree; by reading).** It covers it in part: a press whose own hit test finds the scene gone asks again (`🖐️gesture-owners`, the `asked < PRESS_ASKS_AGAIN` arm). It does not cover a move or release that arrives first: with the document moved and the query still open, `carries_over` is false and the gesture is abandoned before anything asks again.

**Red: `five_hundred_pencil_strokes…` (product).** Stops after stroke 130: the painted scene's point limit, `SCENE_MAX_POINTS` = 262,144, about 2,000 points a stroke, because `CANVAS_FLATNESS` = 0.1/32 flattens every curve for 32× zoom whatever the zoom is. A person's drawing of some 130 long pencil strokes therefore stops painting whole (with the canvas's excess notice). Cures: flatten for the zoom shown (with a ceiling), or raise the limit; the first is the root. Neither is small; no list yet.
