# 🧩️ `RasterHost` state groups and the tests that hang on them (2026-12-24)

Not split now: colour and the tile work change the same files. These are the tests still in the `surface-paint` library test target; each moves with the group whose private state it reads. A test that reads two groups is listed under both.

## Document and its pictures

Fields: `document`, `document_json`, `buffers`, `uploads`, `upload_error`

Tests (20):

- `retained_composite_applies_adjustments_and_updates_implicit_image_extents`
- `paint_stroke_intent_uses_intrinsic_layer_coordinates_without_mutating_pixels`
- `native_bucket_click_is_one_fill_region_intent_in_layer_pixels`
- `missing_pixel_target_does_not_create_an_arbitrary_background_layer`
- `upload_layer_image_decodes_valid_png`
- `upload_raster_image_key_stores_under_given_key`
- `empty_layer_is_transparent_and_does_not_allocate_or_paint_a_checkerboard_asset`
- `paint_mask_stroke_captures_intrinsic_coordinates_on_the_mask_target`
- `identical_document_json_skips_the_reparse`
- `queued_upload_decodes_in_slices_and_matches_the_image_crate`
- `uploads_shares_and_releases_keep_exactly_the_named_images`
- `a_key_that_keeps_changing_still_receives_pictures`
- `upload_witness_changes_on_replacement_and_completion`
- `twenty_strokes_under_lagging_images_are_never_missing_or_drawn_twice`
- `refusal_and_undo_take_away_exactly_their_stroke`
- `another_persons_picture_never_takes_my_stroke`
- `two_layers_keep_and_end_their_own_strokes`
- `held_strokes_composite_with_their_blend_mode_and_eraser`
- `failed_and_restarted_guests_never_leave_a_preview_behind`
- `a_streamed_stroke_is_sent_again_whole`

## Gesture

Fields: `paint_gesture`, `paint_edit`, `pointer_pressure`, `paint_target`, `mask_value`, `active_utility`, `brush_size`, `brush_opacity`, `brush_color`, `brush_hardness`, `pixel_tools`, `keyboard`, `transform`, `content`, `navigation`, `panning`, `pan_last`

Tests (10):

- `raster_host_new_has_sane_defaults`
- `primary_pan_canvas_moves_camera_without_painting`
- `pointer_down_button1_pans_on_move`
- `paint_stroke_intent_uses_intrinsic_layer_coordinates_without_mutating_pixels`
- `paint_stroke_refuses_locked_layers_and_locked_ancestors`
- `paint_stroke_revision_changes_cancel_only_invalidated_gestures`
- `paint_cancel_discards_unpublished_intent_and_accepts_another_stroke`
- `native_bucket_click_is_one_fill_region_intent_in_layer_pixels`
- `set_brush_opacity_clamps_range`
- `paint_mask_stroke_cancels_on_mask_placement_or_target_change`

## View

Fields: `camera`, `viewport`, `composite`, `view_aids`, `selected_ids`, `hovered_id`, `show_selection_chrome`, `theme_clear`, `checkerboard_light_cell`, `checkerboard_dark_cell`

Tests (11):

- `retained_composite_matches_shared_mask_oracles`
- `paint_image_transform_matches_pixel_gesture_coordinates`
- `raster_host_new_has_sane_defaults`
- `set_size_clamps_minimums`
- `set_camera_clamps_zoom_bounds`
- `wheel_screen_changes_zoom_toward_cursor`
- `set_canvas_theme_from_json_updates_checkerboard_for_dark_clear`
- `set_show_selection_chrome_toggles_flag`
- `primary_pan_canvas_moves_camera_without_painting`
- `pointer_down_button1_pans_on_move`
- `sync_interaction_updates_hovered_and_selected_state`

## Previews

Fields: `held`

Tests (11):

- `paint_stroke_intent_uses_intrinsic_layer_coordinates_without_mutating_pixels`
- `paint_stroke_refuses_locked_layers_and_locked_ancestors`
- `paint_mask_stroke_captures_intrinsic_coordinates_on_the_mask_target`
- `a_new_key_sharing_the_old_picture_holds_the_preview`
- `twenty_strokes_under_lagging_images_are_never_missing_or_drawn_twice`
- `refusal_and_undo_take_away_exactly_their_stroke`
- `another_persons_picture_never_takes_my_stroke`
- `two_layers_keep_and_end_their_own_strokes`
- `held_strokes_composite_with_their_blend_mode_and_eraser`
- `failed_and_restarted_guests_never_leave_a_preview_behind`
- `a_streamed_stroke_is_sent_again_whole`

## No host field (17)

Private helpers only (`checkerboard_rgba`, brightness and blur, `ScreenRect`, `dashed_rect_path`) or the private wire types of picking.

- `group_child_world_transform_uses_parent_once`
- `pick_targets_topmost_first`
- `pick_targets_empty_when_missed`
- `navigator_fit_camera_centers_content`
- `navigator_viewport_overlay_tracks_composite_camera`
- `checkerboard_rgba_has_correct_size_and_opaque_alpha`
- `checkerboard_rgba_alternates_cells`
- `apply_brightness_contrast_shifts_brightness`
- `apply_brightness_contrast_clamps_extremes`
- `apply_blur_box_zero_radius_is_noop`
- `apply_blur_box_preserves_uniform_image`
- `apply_blur_box_smooths_a_sharp_edge`
- `screen_rect_contains_and_intersects`
- `screen_rect_union_grows_bounding_box`
- `navigator_fit_camera_json_falls_back_when_document_is_empty`
- `dashed_marquee_outline_alternates_equal_runs`
- `dashed_marquee_is_bounded_by_the_window_and_matches_kurbo`

`composite` under the view and `buffers`/`uploads` under the document is a proposal, to be settled when the split is made. The edge the split has to cut is previews to pictures: `held` lays its patches into `buffers`.
