# Current gesture and Viewer audit delta

The earlier performance and catalogue notes describe an older state; this is source inspection only.

- `settle_taken` now builds a surface/tool/selection-specific demand and calls `with_document_demand`, which lends the instance DOCUMENT session and calls `try_toward(stamp_of(doc), doc.snapshot, demand, usize::MAX)`. The old statement that each step begins with `with_inference` and necessarily deep-compares the snapshot is obsolete. The unbounded fuel value means the source alone does not establish a bounded or sub-millisecond move.
- Taken addressed motion publishes a transient only if preview, gesture or entered group differs; taken addressed non-motion publishes regardless. Typed preview still exists. Motion covers paths, moves and selected cursor/context routes; it preserves gesture stage.
- The editor plan retains one static layer per instance/window only for a committed render operation. The key now includes revision, active view, options, worksets, hidden and isolated elements, and locale; selection, hover, utility and camera are excluded. Busy or absent owner and non-committed render build without retention. The body constructs overlay independently and the mounted test reads `overlay_layers_json` separately from `layers_json`; the old claim of a single JSON lane and mandatory static-layer splice is obsolete. GestureOwner also has retained world and section scene slots and a mesh cache, so the prior claim that both always rebuild is outdated. The exact work on every world/section cache miss was not measured.
- Viewer `reference_birth` now returns `ModelSnapshot::default()`, contradicting the older claim it births Demo. Its authored Demo, House and Office example sources, view-kind `setActiveExample`, required `exampleId` and Migrated classification remain. The catalogue fixture remains present and names House and Office. Source inspection does not prove mounted dispatch, release descriptor or browser behavior.

The `semio-s-artifact-bim-model-gestures-tests` library's private `mirror` module mounts `editor::bim::gestures::app_tests` and `tests` under `cfg(test)`. After the native no-run succeeds, the exact source-derived libtest paths are:

- `mirror::editor::bim::gestures::app_tests::a_move_batch_follows_every_coalesced_sample_and_each_move_paints_only_the_overlay`
- `mirror::editor::bim::gestures::app_tests::a_wall_rubber_band_move_fits_the_one_millisecond_interactive_lane_at_the_95th_percentile` (ignored, release benchmark; explicitly select ignored and run in isolation)
- `mirror::editor::bim::gestures::tests::the_preview_is_typed_state_that_equal_moves_share_and_a_default_one_shows_nothing`
- `mirror::editor::bim::gestures::tests::a_coalesced_batch_follows_every_sample_and_shows_what_the_last_one_shows`

Confirm names with the compiled test binary's list because no binary was run here. The benchmark uses mounted Demo, 200 hover dispatches and the trace site's process-wide percentile ring; it asserts p95 against the interactive lane. It is not a large-model benchmark and cannot establish general large-model p95. Run it alone to avoid other tests contaminating the ring; the timer measures gesture step, not complete browser round-trip and paint.

All explicitly wired Rust module paths in the gestures-tests mirror exist, and the mounted app's `🗃️gesture-running.json` exists and parses. No missing source or fixture blocker was found by this bounded check. This does not establish that the dependency closure compiles, that all runtime fixtures resolve, or that the historical source-admission failure has been fixed. The native no-run and actual tests remain authoritative.
