# Paint Host Performance (findings 3, 4, 8, 9, 10, 12)

Scope: `🧰️framework/🔨️modules/🗺️surface/🎨️paint/` only (`semio-framework-surface-paint`). Source audit: `raster-hot-path-performance-audit-2026-12-06.md`. Behavior is pixel-identical; every change keeps the existing public method names.

## Budget units (finding 10)

- `RasterHost::advance_composite(budget)` and `RasterStackJob::advance(budget)` count steps. While planning, one step is one layer node. While compositing, one step is one pixel of one compositing command (`Begin`, `Draw`, `End`, `Adjust` or `Commit`), see `CompositeJob::render_step` in the pixels crate (`TILE=256` only groups steps, it is not the unit).
- A 4096 x 4096 canvas with five layers is therefore roughly 80 million steps. The old scene build called `advance_composite(65536)` itself and the engine attach calls it again once per frame, so a frame spent about 130k steps on the host thread.
- Now: `advance_composite` performs at most `FRAME_COMPOSITE_STEPS` (65536) whatever the grant, and a scene build advances its own slice of `SCENE_COMPOSITE_STEPS` (16384). There is no wall clock slicing because `Instant` is unavailable on `wasm32-unknown-unknown`; work slicing is deterministic.
- The previous complete composite (`output` and `image`) is never cleared by invalidation, only replaced when the new job completes. A test asserts the 8x8 image is still drawn while the 512x512 one is in flight.

## Compositor (findings 3 and 4)

- `RetainedComposite::invalidate(stack, buffers)` computes a `Revision` (view, layer tree, and the `Arc` identity of every image buffer the tree references, masks included). If the revision equals the one of the job in flight, or of the finished composite, nothing restarts. The old code restarted on every document sync and every upload.
- `RasterDocument.stack` is now `Arc<Vec<RasterStackLayer>>`; the revision shares it, so the tree is copied once per started job (into `RasterStackInput`, which owns its layers) and never per sync or compare. `same_layers` compares fields, so the cost of an unchanged sync is O(layers) and zero copies.
- Upload of pixels equal to the installed buffer keeps the installed `Arc` (no invalidation). Upload to a key no layer references changes nothing in the revision.
- Completion no longer clones the canvas: the pixels `Vec` is moved into one `Arc<Vec<u8>>` shared by `CompositeOutput` and the scene `RasterImage::rgba8`. `composite_pixels()` now returns `CompositePixels<'_> {width, height, pixels: &[u8]>`.
- Limit: the pixels crate composites the whole stack per job, so a changed layer still recomposites everything. Per-layer partial results or a dirty rect need `RasterStackJob`/`CompositeJob` support in `🔲️pixels/🧩️compositing` (out of scope). This module now guarantees the job only starts when something it reads changed.

## Marquee dashes (finding 8)

- `Stroke` supports `dash_pattern`, but vello expands dashes on the CPU over the whole perimeter, so native dashing moves the 130k segments instead of removing them. `dashed_rect_path(x, y, w, h, dash, visible)` therefore emits only runs inside the viewport (in the marquee's local space, padded by 8/zoom) at the exact phase of the full outline, capped at `MARQUEE_DASH_LIMIT` (16384).
- Result at zoom 32 on an 8192 x 8192 marquee with an 800 x 600 viewport: 5600 runs (was 131072). The count follows the viewport, not the zoom.

## Uploads (finding 9)

- New module `📥️image-upload`: `begin_upload_image_key`, `begin_upload_layer_image`, `advance_uploads(units)`, `cancel_uploads`, `uploads_pending`, `upload_progress_json`. It wraps the owned resumable `PngScanlineDecoder::step`. A unit is one compressed or inflated byte, a finished scanline is charged `8 * width + 2`. Progress is rows done over rows total; cancellation drops the queue and keeps installed images; a corrupt stream is dropped and reported in `upload_progress_json`.
- The header is validated by `begin` (bad signature, truncated chunks, size limits), so invalid bytes are still rejected immediately.
- `advance_composite` drains uploads before compositing (a composite built before its image lands would be thrown away), and a scene build advances `SCENE_UPLOAD_UNITS` (32768).
- `upload_raster_image_key` and `upload_layer_image` stay as the cold synchronous form (begin, then drain) for callers that cannot yield; the wasm session still uses them.
- Follow-up outside this module: `🧰️framework/🛍️products/💻️os/.../🖌️paint-editor-and-composite/🦀️.rs:52` calls the synchronous `upload_raster_image_key` for every asset; switching it to `begin_upload_image_key` makes the product non-blocking.
- Interlaced PNGs are still decoded eagerly inside `PngScanlineDecoder::from_vec` (documented in the pixels crate), so for those `begin` itself is not sliced.

## Document JSON (finding 12)

- `sync_document_json` keeps the last parsed JSON text and returns at once when the new text is byte-equal (no parse, no extent refresh, no invalidation). A failed parse leaves both the document and the kept text untouched. A different text whose layers composite alike still parses but keeps the composite through the revision.

## Tests

Language-agnostic fixtures: `🧪️tests/🧫️fixtures/🔁️composite-revision/🔣️.json`, `🧪️tests/🧫️fixtures/🧵️dashed-marquee/🔣️.json`. Third-party oracles: the `image` crate (PNG encode and decode) and `kurbo::dash` (new dev-dependency) for the dash phase.

- `composite_survives_syncs_and_uploads_that_keep_its_revision`: seven cases, each checked with the job in flight (progress does not reset) and after completion (not pending, same pixel pointer).
- `identical_document_json_skips_the_reparse`.
- `scene_build_slices_the_composite_and_keeps_the_previous_image`.
- `queued_upload_decodes_in_slices_and_matches_the_image_crate`.
- `dashed_marquee_is_bounded_by_the_window_and_matches_kurbo`: exact clipped runs, bounded count at maximum zoom, cap on an unbounded window, equality with kurbo's dasher on three rectangles.
- Existing tests adjusted only for the new signatures: `dashed_rect_path` takes the visible rectangle, `composite_pixels()` returns slices.

No `repo bench` pattern exists for this module (`repo bench` measures repository tooling objectives), so there is no micro-benchmark; the counts above are asserted in tests instead.

## Results

`repo cargo --store=shared --configuration=prototype -- test -p semio-framework-surface-paint --lib`: **86 passed, 0 failed**, no warnings from the paint crate.

History: the first run was 83 passed, 3 failed.
- `retained_composite_matches_shared_mask_oracles` failed with `retained work actual allocation marker occupied`: `RasterStackJob::advance(budget > 1)` allocates twice under one `alloc` marker. The compositor now drives the job one step per call, each with a fresh `RetainedWorkLedger` (a shared ledger stalls planning, seen in the second run). This was a latent failure of any grant above 1, one of the earlier native failures.
- `queued_upload_decodes_in_slices...`: the test compared progress after the queue emptied (the totals reset to 0); now only asserted while pending.
- `composite_survives_syncs...`: the persistent-ledger stall above.

Dead code removed: `image_from_rgba`, the now-unused `use super::*` in `⚠️errors-and-pixels`, the unused `FromValue`/`ToValue` imports in the crate root, the never-read fields of `LayerNode::Adjustment` (now a unit variant), and the unnecessary `raster_host::`/`canvas::` qualifications in tests.

Product call site: `engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs` now calls `begin_upload_image_key`; the existing `advance_raster_composite` -> `advance_composite` drains the queue within each frame grant. Compiling its crate (`semio-renderer-wgpu`, `check --lib`) failed twice in the repo tooling before the compiler (`Preparation defining root differs from its owner`, in `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody`), so that edit is not compiler-verified; the signature is unchanged (`Result<(), FrameworkSurfacePaintError>`, result ignored).
