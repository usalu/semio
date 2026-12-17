# Navigator Overlay Freshness

The navigator overlay is a pure `RasterHost::navigator_viewport_overlay_json` read. The overlay previously borrowed the host through `with_raster_host_mut`, which unconditionally incremented the engine surface scene revision. Scene painting stages a packet before the overlay is read; the changed revision then makes that very packet stale. The active Raster browser probe reached this path with both a composite camera and viewport.

The overlay now uses an immutable registry borrow. The adjacent language-neutral fixture and Rust regression stage the real navigator scene, verify the expected positive overlay rectangle and unchanged staged scene/document/metrics freshness, then verify that a real camera mutation changes the scene revision. The independent Bun SQLite oracle produced `[-160,-120,640,480]`. Other read-only uses of the mutable helper were inspected; they belong to interaction and selection paths rather than the observed overlay paint path.

The targeted Rust regression has not been run because a heavy build was held for the coordinated managed cut: `repo test-rust semio_renderer_wgpu_engine_attach_tests_2::engine_canvas::paint2d_engine_tests::navigator_overlay_keeps_the_staged_scene_fresh`. No Rust red/green result is claimed.
