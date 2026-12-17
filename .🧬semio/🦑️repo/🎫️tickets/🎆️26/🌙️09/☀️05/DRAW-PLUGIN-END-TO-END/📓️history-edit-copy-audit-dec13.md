# Draw Commit and History Path Copy Audit

The staged `drag-path-points` cold diff uses `translate_world_path_points` and `diff_set_path_geometries`, producing full replacement segments. Its inverse computes sparse edits for change detection but builds `update_path_geometry` with `path.segments.clone()`.

The retained `DrawingMutationCandidateAuthority::step_apply` dispatches `DragPathPoints` to `apply_selection_transform` in host `🧰️owned/🪜️candidate-step/🦀️.rs:386`. That function calls `<DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff`, then replaces path segments with `segments.clone()` and retires the old collections in `🧰️owned/🧩️mutation-candidate/🦀️.rs:218`. Thus this retained route calls cold diff, not funded sparse path apply.

The similarly named sparse path patch test in host `🧰️owned/📐️footprint/🧪️tests/🔬️unit/🦀️.rs:139` tests cold application of full `path_segments` plus controlled retirement. Geometry exposes `patch_path_point` and the stage adds `translate_world_path_segment_edits`; neither establishes funded segment application in the retained commit route.

Cold history replay calls `operation.inverse(base)` in store `🔁️replay/⏩️replay-owned-state-operations/🦀️.rs:454`. The exact mounted history route to that cold function was not established in this audit. No source files were changed and no builds run.
