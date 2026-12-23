# grid3d: take over scene paging

Template: `wfc3d-paged-scene.patch` (this folder), background in `instance-limits.md`. Not compiled.

1. Add one helper in the editor preview that takes the scene by value and an `Option<semio_plugin::WindowResourceRequests>`: `Some` calls `semio_plugin::scene_surface_with_resources`, `None` calls `scene_surface` (wfc3d: `preview_surface`).
2. Use it at the three surface sites: `✏️editor/…/👁️preview/🦀️.rs` (about line 101), `✏️editor/…/🧱️grid/🦀️.rs` (about line 302), `👁️viewer/…/👁️preview/🦀️.rs` (about line 73).
3. Get the requests with `semio_plugin::WindowResourceRequests::scene(view_state, BODY_KEY)`, each body with its own key, and pass them down from the render entry points (`✏️editor/🦀️.rs` about lines 1176-1177, `👁️viewer/🦀️.rs` about line 114; also the request-context render if it draws the same bodies).
4. Leave the delta lane as it is: grid3d sends changed cells only (`preview_instances_delta_json`), so it has no double records.
5. Add the test `a_large_document_assembles_a_paged_surface` from the wfc3d preview tests, with a grid of about 10,000 solved cells.
6. No React change is needed; run your Rust editor and viewer tests.
