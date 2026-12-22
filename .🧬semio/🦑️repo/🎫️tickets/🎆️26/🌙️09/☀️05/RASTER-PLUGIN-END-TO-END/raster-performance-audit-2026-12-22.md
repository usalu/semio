# Raster plugin runtime performance audit (read-only), 2026-12-22

Subject: why editing a 4000 x 4000 image with 20 layers feels slow. Read-only. No build, cargo, test, server or state-changing git command was run. Only this file was created. All statements come from reading source. Nothing here is a measurement.

## Legend

- [S] Confirmed in source: the code path exists as cited. Cost or frequency still needs a measurement.
- [H] Hypothesis: follows from the source but depends on runtime behavior I could not read (dispatch scheduling, render triggers, GPU caching).
- [E] Estimate from reading only. Assumptions are stated. Never a timing.

## Path aliases (used in citations)

- P2H = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost`
- SP = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`
- PX = `🧰️framework/🔨️modules/🔲️pixels`
- R = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`
- RO = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned`

Line numbers are from the files as they stand on 2026-12-22. Two `grep` results were not re-read in full. They are marked where they matter.

## Summary

The stroke itself is cheap: it is rasterized only inside the stroke's bounding box [S]. The cost sits around it:

1. Every render of the composite window PNG-encodes every layer image, base64-encodes it and ships it in the scene. A stroke tick triggers such a render [S, frequency H].
2. Every change to that asset string makes the browser re-upload every asset. Each upload is a synchronous PNG decode on the main thread [S].
3. Any layer change restarts a full-stack, per-pixel composite with no dirty region [S]. Step count is about W x H x commands [E: about 336 million for 20 flat layers at 4000 x 4000].
4. A stroke tick restarts that composite, so the on-screen composite may lag during the whole stroke [S mechanism, H frequency].
5. Each pixel commit copies and hashes the whole layer and keeps the old full layer in undo history [S].

---

## 1. Brush stroke: pointer move to on-screen pixels

### Per event, in order

1. Pointer move goes to the overlay `div`, not the parent input `div`. The overlay is a sibling rendered after it, so it sits on top [S]: `P2H/🟦️.tsx:802-817` (input div), `P2H/🟦️.tsx:821` (overlay mounted), `P2H/✍️editing/🟦️.tsx:396` (overlay div). Parent `onPointerMove` (`P2H/🟦️.tsx:604-649`) therefore does not see brush moves. A browser hit test will confirm this [H].
2. Overlay `move` (`P2H/✍️editing/🟦️.tsx:326-363`):
   - `localPoint` calls `getBoundingClientRect()` on every move (`:260`, `:345`).
   - Sub-half-pixel moves are dropped (`:346`).
   - `setGesture([...points.current])` copies the whole stroke array into React state on every move (`:357`). Cost O(n), n = stroke points, capped at 2048 (`⌨️keyboard/🟦️.ts:9`, `R/🗿…/🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs:32`).
3. Overlay effect re-runs because `gesture` is a dependency (`:186-217`, dependency list at `:217`):
   - `canvas.width` and `canvas.height` are reassigned on every run (`:191`). This reallocates the overlay backing store at viewport x dpr size every move [S].
   - `ctx.drawImage(maskCanvas)` runs when a mask overlay exists (`:201`). This is a full-canvas blit every move [S].
   - The stroke polyline is rebuilt from all gesture points (`:207-212`, `for (const point of gesture) ctx.lineTo`). O(n) per move, O(n squared) per stroke [S].
4. Every `STROKE_STREAM_BATCH = 16` samples: `dispatch("paintStroke", {phase:"stream", xs, ys, gesture})` (`:61`, `:351`, `:360`). `dispatch` returns a promise that is not awaited (`:267-269`).
5. Runtime side, per stream tick:
   - `handle_in_window` builds the leaf and calls the paint tool (`R/✏️editor/🎮️commands/🖌️paint-stroke/🦀️.rs:356-397`, leaf at `:383`).
   - `continue_stream` clones the whole accumulated leaf, then upserts it into the transient (`…paint-stroke/🦀️.rs:202-207`; the clone is `:205`). O(n) per tick.
   - `PaintStrokeWork::copy_old` copies all previously stored points out of the window transient on each continuing tick (`R/…/🖌️paint-stroke/🧵️work/🦀️.rs:61-63`, stage 7 at `:141`). O(n) per tick.
   - Stage 12 applies the leaf to a candidate snapshot with `RasterOneItemApply::advance_controlled` (`…🧵️work/🦀️.rs:158-166`). Stage 13 admits the candidate as a shared allocation (`:167-179`). [S]
   - The incremental path works: `PreviewSeed` skips the already-applied prefix (`RO/🧩️mutation-candidate/🦀️.rs:641`; `R/…/🖌️paint-stroke/🦀️.rs:120-128`; pixel-compute `:157`). [S]
   - Stroke rasterization is bounded by the stroke box: `stroke_bounds_from(points, size, w, h, applied)` (`PX/✍️editing/🦀️.rs:270-296`), used by `StrokeSweep::begin` (`:325-329`). Cost follows the stroke's area, not the image. [S]
6. The Composite window renders the preview. `render_raster_body` uses `preview.unwrap_or(doc.snapshot)` (`R/✏️editor/🖥️app/🦀️.rs:495-505`, `cached_stroke_preview` in `R/…/🪟️windows/🖼️composite/🫧️transient/🦀️.rs`). So the in-flight stroke is part of the document the window renders. [S]
7. Each window render calls `raster_scene` (`R/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️composite/🦀️.rs:60`). `raster_scene` calls `assets_json_from_document` (`R/✏️editor/🧰️scene-helpers/🦀️.rs:70-74`). That function resolves every asset with `raster_asset` (`R/🚪️io/🎞️scene-projection/🦀️.rs:29-35`). `raster_asset` calls `raster_asset_from_semio_image_snapshot` (`R/🚪️io/🪪️asset-and-kind/🦀️.rs:7-10`), which clones the full RGBA buffer (`R/🚪️io/🌉️semio-bridge/🦀️.rs:107`) and runs the non-incremental `encode_png` on it (`:108`). [S]
8. Scene reaches the browser as `documentSyncJson` plus `assetsJson` (base64 PNG per asset). `syncAll` runs (`P2H/🟦️.tsx:359-400`):
   - `syncDocumentJson` is skipped when the string is unchanged (`SP/🖥️raster-host/🦀️.rs:233`), otherwise parses the whole document (`:236`; `SP/📄️document-json/🦀️.rs:197`). [S]
   - When `assetsJson` string changes, every asset is re-uploaded (`P2H/🟦️.tsx:370-378`). Bytes come from `base64ToBytes`, a per-byte JavaScript loop (`P2H/🟦️.tsx:100-105`). Then `uploadRasterImageKey` (`SP/🌐️wasm-session/🦀️.rs:165-167`) decodes synchronously (`SP/📥️image-upload/🦀️.rs:94-95`). See suspect 2.
   - `install_image` compares full decoded pixels, then replaces the Arc and invalidates the composite (`SP/📥️image-upload/🦀️.rs:82-88`). Pixels are compared after decode, so an unchanged asset is still fully decoded.
   - `renderFrame` at `P2H/🟦️.tsx:399`.
9. Composite restarts from zero (see Path 2). The old output stays visible until the new job completes (`SP/🧩️compositing/🦀️.rs:95-100`, `:163-165`). [S]
10. Commit on pointer up: `P2H/✍️editing/🟦️.tsx:364-392` sends the remaining path with phase `commit` (`:377-381`). See Path 5.

### Scaling
- Overlay work scales with stroke length n (up to 2048) and viewport size (canvas reset). Not with the dirty region.
- Stroke rasterization scales with stroke box area. Good.
- Per tick the render path scales with the number of layers times full image size, because every asset is re-encoded [S]. [E] for 20 layers at 4000 x 4000, the raw input to PNG encoding is about 1.28 GB per render (20 x 64 MB, assuming 20 full-size pixel assets). This is a volume, not a time.

### Copies, encodes, serialization, boundary
- Per tick, JS to runtime: JSON with up to 16 samples [S].
- Per tick, runtime to browser: base64 PNG for all assets in one JSON string [S].
- Per changed assets string, browser to wasm: one copy of each asset's bytes [S].
- Per changed assets string, the browser also parses the JSON with `JSON.parse` (`P2H/🟦️.tsx:91-95`) and again in the paint witness memo (`:147`, `:265`). [S]

### Chunking, cancellation, progress
- Stroke work is grant-chunked: at most 1024 units per step, with cancellation checks (`…🧵️work/🦀️.rs:132`). [S]
- Scene projection (`assets_json_from_document`) is synchronous: no chunking, no cancel, no progress [S].
- Asset upload is synchronous (`drain_uploads` with `usize::MAX`, `SP/📥️image-upload/🦀️.rs:89-95`). Not cancellable [S].
- Composite has progress (`SP/🧩️compositing/🦀️.rs:103`, shown at `P2H/🟦️.tsx:836-913`) and cancel (`:862`, `:906`). [S]

---

## 2. Layer compositing after an edit

### Trigger and scope
- Revision = view + layer tree (`Arc` pointer and field equality) + the exact image `Arc`s referenced (`SP/🧩️compositing/🦀️.rs:63-72`). Any layer field change or new image restarts the job [S].
- `invalidate` discards the in-flight job and restarts from zero (`:95-100`). No dirty region, no per-layer cache [S].
- `input()` copies the layer tree (`source.to_vec()`, `:112`) and Arc-clones referenced images (`:146`). Cheap for pixels, O(layers) for the tree [S].
- `layers()` refuses trees over 1024 nodes (`:22`) [S].

### Per-step work
- Job compiles one `Draw` command per visible pixel layer, plus `Commit` (`PX/🧩️compositing/🦀️.rs:134-138`, Draw at `:138`; hidden layers skipped by the `active` test). [S]
- Total steps = commands x W x H (`PX/🧩️compositing/🦀️.rs:137`). Every command visits every pixel. Empty or outside-bounds pixels are still counted (`render_step` `:143-179`, `index_at` returns None and the step still increments `completed`). [S]
- Per pixel, `Draw` does an inverse affine, an RGBA fetch and f64 source-over (`:143-179`). [S]
- Output is a single `Arc<Vec<u8>>` shared with the scene (`SP/🧩️compositing/🦀️.rs:163-164`). No copy at completion [S].
- Temporary buffers are per tile of 256 pixels, not full canvas (`TILE=256` at `PX/🧩️compositing/🦀️.rs:53`; buffers grow to `TILE` at `:140`). Memory: one candidate output `count x 4` bytes (`:141`). [S]

### Frame budget
- `FRAME_COMPOSITE_STEPS = 65536` per call (`SP/🧩️compositing/🦀️.rs:10`, clamp at `:150`). [S]
- The loop calls `job.advance(1, &mut RetainedWorkLedger::new(STOCK), &mut None)` once per step, 65536 times per frame (`:158-159`). A new ledger is built per step [S]. The ledger constructor initializes a 64-entry array (`🌱️value/📋️list/🔗️persistent/🎟️work/🦀️.rs:8`). Its cost per call is [H].
- Scheduling: while pending, the canvas scheduler re-invokes `renderFrame` (`P2H/🟦️.tsx:855-861`). Per frame progress is one budget slice [S].
- [E] For 20 flat pixel layers at 4000 x 4000 with commands = 21: 16.0 M x 21 = about 336 M steps. At 65536 steps per frame that is about 5100 frames, about 85 s at 60 Hz if nothing else runs. Assumes one frame per budget and no other load.

### Chunking, cancellation, progress
- Chunked by frame budget [S]. Cancellable (`cancelRender`, `P2H/🟦️.tsx:862`). Progress JSON (`SP/🧩️compositing/🦀️.rs:103`). [S]
- Note: the flatten path uses a different, 256-step composite (`ticket/…/flatten-latency-audit-2026-12-13.md`). The viewer path above uses 65536 per frame.

---

## 3. Opacity or blend change

### Chain
1. UI dispatches a layer patch (`R/…/🩹️patch-layer/🦀️.rs`, `R/…/🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs`, 511 lines, not read in full). [H on exact mechanics]
2. Document JSON changes, then `sync_document_json` parses it (`SP/🖥️raster-host/🦀️.rs:232-236`, `SP/📄️document-json/🦀️.rs:197`). [S]
3. `invalidate_composite` (`SP/🖥️raster-host/🦀️.rs:242`) → `Revision` differs because `same_layers` compares `opacity` and `blend_mode` (`SP/🧩️compositing/🦀️.rs:48-50`) → full restart (Path 2). [S]
4. The render that carries the new document calls `raster_scene`, so all assets are PNG re-encoded (Path 1, step 7). [S for the chain; H that every opacity change re-renders the window]
5. Browser: `assetsJson` is unchanged in content, so no re-upload (`P2H/🟦️.tsx:370`). [S]

### Scaling
- Layer count, plus the full W x H of every layer in the composite (Path 2). Not the dirty region.
- Cost of the patch itself, excluding composite and render, is not determined.

---

## 4. Pan and zoom

### Per event
- Hand tool, middle button or space pan goes through the overlay's pan branch (`P2H/✍️editing/🟦️.tsx:315`, `:338-341`). Each move calls `onCameraChange` (`:340`). [S]
- `onCameraChange` (`P2H/🟦️.tsx:821` prop) does: `cameraRef` update, wasm `setCamera`, wasm `renderFrame`, and `dispatch("setCamera")`. The dispatch is per pointer event, not throttled. [S]
- Wheel zoom: parent `onWheel` (`P2H/🟦️.tsx:723-736`) calls `wheelScreen`, `renderFrame`, `dispatch("setCamera")` per wheel event. The overlay forwards wheel (`P2H/✍️editing/🟦️.tsx:396`). [S]
- Pan does not change `Revision` (no camera field in `SP/🧩️compositing/🦀️.rs:63-72`), so no composite restart. [S]
- The wasm render rebuilds the scene and draws the cached composite image (`SP/🖥️raster-host/🦀️.rs:324-345`, `SP/🌐️wasm-session/🦀️.rs:24-40`). Whether the GPU re-uploads the image on each frame is [H, not traced].
- The runtime `set-camera` command is refused in its direct handler and routed to retained work (`R/…/📷️camera/🦀️.rs:18-20`). How the camera reaches the window config was not traced.
- The composite window's `camera_json` is taken from `window.viewport` (`R/…/🖼️composite/🦀️.rs:61`). If a `setCamera` updates that viewport and a config change re-renders the composite, every pan step also re-encodes all assets [H].

### Scaling
- Wasm render per event: scene build plus one image draw [H, cheap if the image is cached].
- Runtime dispatch per event: unknown cost, but the rate is pointer rate [S].
- If the [H] re-render path holds: full asset PNG encode per event (Path 1).

### Chunking, cancellation, progress
- None for the dispatch. No progress shown for camera.

---

## 5. Undo and redo

### Commit of a pixel edit
- Publication captures the changed region (`RO/🔲️pixel-publication/🦀️.rs:57-64`). [S]
- Two candidate paths exist for building the new image:
  - a. Grant-based `RasterImagePayload::from_owned` (`RO/🔲️pixel-publication/🦀️.rs:73-75`). Chunked. [S]
  - b. Synchronous `painted()` / `reshaped()` → `filed()` (`R/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:132-150`). `painted` clones the whole source image (`:133`). `filed` hashes the entire image in a synchronous loop (`:145-146`, `while !hash.advance(&image,32_768)`).
  - I did not resolve which of a or b the commit path uses for each mutation. [H]
- Content key = SHA-256 over the full image, in 32 KiB grants (`R/🔑️content-hash/🦀️.rs:112-142`). Grant-based in itself, but the caller in path b is a synchronous loop. [S]
- Forward diff: new asset filed under its key; old asset released when unshared (`R/…/🖌️repaint-canvas/🦀️.rs:217-240`, release insert at `:233`). [S]
- Inverse: `inverse-and-absorb` re-inserts the released asset as a full clone (`R/🧬️schema/🔺️diff/🧮️inverse-and-absorb/🦀️.rs:136-138`, `raster_image(&base.assets, key)`). So every undo entry for an edited layer holds the full old layer image. [S]
- [E] 4000 x 4000 x 4 bytes = 64 MB per undo entry per edited layer (about 61 MiB). Assumes the old asset is unshared.

### Undo and redo application
- Applying a region patch clones the whole layer buffer and then copies the region (`R/…/🖌️repaint-canvas/🦀️.rs:188-205`; clone at `:205`). [S]
- Applying an asset swap re-files the asset and re-renders all assets on the next scene projection (Path 1). [S for the chain]
- Region inverses are bounded (`inverse_pixel_region`, `:180-185` copies only the region samples). Only for region-form mutations. [S]

### Chunking, cancellation, progress
- Grant-based publication phases are chunked (`RO/🔲️pixel-publication/🦀️.rs` `step`, `:57-64`). [S]
- Synchronous `filed` / `painted` paths are not chunked. [S]
- Undo and redo dispatch is outside the raster plugin and was not traced.

---

## 6. Magic wand

### Chain
1. Pointer down: `pick` → `select("wand", [point])` (`P2H/✍️editing/🟦️.tsx:267`, `:323`). [S]
2. `dispatchEdit("selectPixels", {…, width, height, path})` (`:252`). [S]
3. Rust `select-pixels` (`R/✏️editor/🎮️commands/🎯️select-pixels/🦀️.rs`):
   - Flood starts as `PixelFloodSelectionJob::uniform` when there is no expected image key (`:189`), otherwise from the layer's source image.
   - Flood source demand is `count x 6` capacity bytes (`:273-275`). Coverage is `count` bytes (`:119`, `:141-143`).
   - Work is grant-driven (`advance_controlled`, `:196-206`, `advance_budget_with_control`). [S]
4. Result: `pixelSelectionJson` spans (compact). TS `restoreSelection` (`P2H/✍️editing/🟦️.ts:109-126`) expands spans to a full `Uint8Array(w·h)` via `scanSelection`, which is a closure call per pixel in 32768-element macrotask slices (`:69-81`, `setTimeout` at `:78`). [S]
5. Mask overlay (`P2H/✍️editing/🟦️.tsx:164-185`): creates a full-size `ImageData` (`:171`), then a JavaScript loop over every pixel with four neighbor tests (`:172-180`), yielding every 32768 pixels (`:179`), then `putImageData` (`:182`). [S]

### Scaling
- Whole image (w·h), not the selection box. Every selection change re-runs steps 4 and 5 [S].
- [E] 16.8 M pixels for 4000 x 4000 in step 4 and 5 per selection change. Estimate is O(w·h) JavaScript work per change, not a time.

### Chunking, cancellation, progress
- Rust side grant-chunked and cancellable [S]. TS slices are cancellable via `AbortController` [S].
- `progress` shown for restore (`:99`, `:413-415`) [S].

---

## 7. Filter apply

### Chain
1. `filterImage` → `dispatchEdit("applyFilter", {layerId, filter, amount})` (`P2H/✍️editing/🟦️.tsx:256`). [S]
2. Leaf `apply-filter` (`R/…/🧬️schema/🧬️mutations/🌈️apply-filter/🦀️.rs`, 208 lines; not read in full). Command `R/✏️editor/🎮️commands/🌈️apply-filter/🦀️.rs` resolves the filter.
3. Pixel compute runs Operation then Edit phases (`RO/🔲️pixel-compute/🦀️.rs:190-200`; Edit at `:254`, with `work_budget.min(65536)`). Grant-chunked. [S]
4. Publication (Path 5): whole-layer new asset, SHA-256 over it, full old asset held in the inverse. [S]
5. Next render re-encodes all assets (Path 1). [S for the chain]

### Scaling
- Whole layer (W x H), then whole-image publication. Selection clip applies inside compute [S].

### Chunking, cancellation, progress
- Compute is grant-chunked and cancellable. Progress at the TS side is `pending`/`busy` only [S]. Publication cost is not chunked where the synchronous `filed` path is used (Path 5).

---

## 8. PNG import

### Chain
1. Base64 ingress (`R/✏️editor/🎞️reserved-import/🪜️base64/🦀️.rs:60-66`, `Base64Ingress` cursor). Grant-chunked [S].
2. PNG decode: `PX/📷️png/📥️decode/🦀️.rs` is a paged, grant-driven state machine (`next_work_unit_demand` at `:291`). [S for the type; H for the import command's exact call]
3. Interlaced (Adam7) PNGs: `PX/🔄️scanline-decoder/🦀️.rs:260-268` runs `zlib_decompress` on the whole IDAT, then builds all rows. Not chunked, full inflate [S].
4. Non-interlaced: streaming scanline decoder (`PX/🔄️scanline-decoder/🦀️.rs:133`, `:318` `step`). Driven by frame in uploads (`SP/📥️image-upload/🦀️.rs:38-44`). Synchronous when called via `upload_raster_image_key` (`:94`). [S]
5. Installed image triggers invalidation (Path 2).

### Scaling
- Compressed size and decoded size (W x H x 4). Decoded is 64 MB for 4000 x 4000 [E].

### Chunking, cancellation, progress
- Ingress and paged decode chunked and cancellable [S]. Interlaced path not chunked [S]. Browser upload path synchronous [S].

---

## 9. PNG export

### Chain (`R/✏️editor/📤️export/🦀️.rs`, `🧵️work/🦀️.rs`)
- Phase 0: prepare (`🧵️work/🦀️.rs:14`).
- Phases 1 to 3: a full composite, `composite.take_result` (`export/🦀️.rs:68`). Same cost as Path 2 again [S].
- Phases 4 to 7: incremental PNG encode, `png.advance` (`export/🦀️.rs:110`). [S]
- Phase 10: base64 pages, `BASE64_INPUT_BYTES` (`:45`), loop at `:159-167`. Pages go into `ArtifactOutputChunks`. [S]
- Progress strings (`:56-57`), cancel (`🧵️work/🦀️.rs:180`). [S]
- Encoder: `PX/📷️png/✍️encode/🦀️.rs` `PngEncodeJob`. Output buffer reserved in full up front (`:83`), `advance` budgeted (`:113`). [S]
- Separate non-incremental encoder `encode_png` (`PX/📤️png-encoding-core/🦀️.rs:9-15`, `pack_idat` at `:35-47` builds the full filtered buffer, `row.to_vec()` per row) is still used by asset conversion (`R/🚪️io/🌉️semio-bridge/🦀️.rs:108`). [S]

### Scaling and memory
- Composite cost (Path 2) plus encode, once per export.
- Peak live data is at least raw composite (64 MB) + PNG output + base64 pages (about 4/3 of PNG). [E]

### Chunking, cancellation, progress
- Export is chunked, has progress and cancel [S]. The asset conversion path used during render is not [S].

---

## 10. Document open and save

### Open / sync
- Document JSON parse on change: `SP/🖥️raster-host/🦀️.rs:232-236`. Identical string returns early (`:233`). Good. [S]
- Document sync payload omits pixels (`R/🚪️io/🎞️scene-projection/🦀️.rs:13-19`, comment at `:6-10`). Positive. [S]
- Pixels arrive separately as `assetsJson` (Path 1 and 2 costs apply).

### Save
- Raster's own durable forms: `🚪️io/📝️text` (JSON), `🚪️io/💾️binary`, `🚪️io/🪶️sqlite`. Not traced in depth.
- A prior note (`brush-stall-static-trace-2026-12-08.md`) describes the store's durable-group canonical JSON writing one byte per item, which would apply to large saves. Not re-verified this session. [H]

---

## 11. Ranked suspected bottlenecks

Ranked by expected effect on how the editor feels. Ranking is a judgment from reading, not a measurement.

### 1. Every render re-encodes all asset images to PNG and base64 [S chain; H frequency and magnitude]
- Why: `assets_json_from_document` → `raster_asset` → clone + `encode_png` + base64 for each asset, unconditionally, on every scene projection (`R/🚪️io/🎞️scene-projection/🦀️.rs:29-35`; `R/🚪️io/🌉️semio-bridge/🦀️.rs:107-108`; `R/✏️editor/🧰️scene-helpers/🦀️.rs:74`; render at `R/…/🖼️composite/🦀️.rs:60`).
- Fix: cache the encoded asset by content hash (the hash already exists: `R/🔑️content-hash/🦀️.rs`). Send asset digests, and send bytes only for digests the browser lacks. Or send raw RGBA with a digest, which also drops the PNG round trip. Never clone full RGBA just to encode it.
- Files: `R/🚪️io/🎞️scene-projection/🦀️.rs`, `R/🚪️io/🪪️asset-and-kind/🦀️.rs`, `R/🚪️io/🌉️semio-bridge/🦀️.rs`, `R/✏️editor/🧰️scene-helpers/🦀️.rs`, `P2H/🟦️.tsx:370-378`.
- Measure: Rust benchmark. Build a 20-layer, 4000 x 4000 `RasterSnapshot` (reuse `canvas(side)` from `RO/🧪️tests/stroke-performance.rs:18-24`), time `assets_json_from_document`. Browser: `performance.mark` around the scene projection in the runtime, and count scene projections per stroke tick and per pan step.

### 2. Every assets string change re-decodes every asset synchronously on the main thread [S]
- Why: `syncAll` re-uploads all assets when the string changes (`P2H/🟦️.tsx:370-378`); `base64ToBytes` is a per-byte loop (`:100-105`); `uploadRasterImageKey` drains synchronously (`SP/📥️image-upload/🦀️.rs:94-95`); `begin` never skips an unchanged key (`:23-33`); `install_image` compares after decode (`:82-88`); two `JSON.parse` of the whole assets string per change (`P2H/🟦️.tsx:91-95`, `:147`).
- Fix: diff by key in TS (`Map<key, digest>`), upload only changed keys. Drive uploads through the frame scheduler (`advance_uploads`), not `drain_uploads`. Replace the per-byte `atob` loop with a chunked or native base64 decode. Skip decode when the key's digest matches the installed one.
- Files: `P2H/🟦️.tsx:91-105, 147, 370-378`; `SP/📥️image-upload/🦀️.rs:23-33, 82-95`; `SP/🌐️wasm-session/🦀️.rs:165-167`.
- Measure: browser `performance.mark` around `syncAll` (`P2H/🟦️.tsx:359`) with 20 assets; Rust bench `upload_raster_image_key` for one 4000 x 4000 PNG.

### 3. Full-stack, per-pixel recomposite on every change; no dirty region and no layer-bounds culling [S; E for step count]
- Why: restart on any revision change (`SP/🧩️compositing/🦀️.rs:95-100`); step = one pixel per command, over the whole canvas (`PX/🧩️compositing/🦀️.rs:134-179`); [E] about 336 M steps for 20 layers at 4000 x 4000.
- Fix: tile the composite (for example 256 x 256 tiles) and keep per-layer tile results. Recomposite only tiles intersecting the changed layer's transformed bounds. Skip Draw outside a layer's bounds (iterate only its rectangle). Hoist the ledger out of the loop. Longer term, add per-tile SIMD-friendly loops.
- Files: `SP/🧩️compositing/🦀️.rs`, `PX/🧩️compositing/🦀️.rs`, `PX/🧩️compositing/🗂️layers/🦀️.rs`.
- Measure: Rust bench of `CompositeJob` for 4000 x 4000 x 20 flat layers: wall time and steps per second, then compare a dirty-tile variant. Browser: count frames from first `renderFrame` until `renderProgressJson().pending` is false (`SP/🌐️wasm-session/🦀️.rs:110-115`).

### 4. Stroke ticks restart the composite every 16 samples; the on-screen composite lags for the whole stroke [S mechanism; H frequency]
- Why: the Composite window paints the preview document (`R/…/🖥️app/🦀️.rs:495-505`); a changed preview asset is a new `Arc`, which changes `Revision` (`SP/🧩️compositing/🦀️.rs:63-72`); each restart starts from zero (`:95-100`), so it never finishes before the next tick if a full composite takes seconds.
- Fix: during a stroke, composite only the active layer's dirty tile, or keep the committed composite and draw the stroke preview as a separate layer on top. Coalesce ticks to the composite rate.
- Files: `R/✏️editor/🖥️app/🦀️.rs`, `SP/🧩️compositing/🦀️.rs`, `SP/🖥️raster-host/🦀️.rs`.
- Measure: browser trace during a 2000-point stroke, counting composite restarts and `renderFrame` calls. Rust: count `invalidate` calls per stroke with a test hook.

### 5. Each pixel commit copies and hashes the whole layer, synchronously in one path [S; H which path is used]
- Why: `painted` clones the source (`R/…/🖌️repaint-canvas/🦀️.rs:133`); `filed` hashes the whole image in a synchronous loop (`:144-146`); `painted_region` clones the buffer (`:205`).
- Fix: dirty-rect commits. Store changed tiles as content-addressed chunks, hash each tile with a bounded grant, and drop the full source clone (move or write in place into the new tile buffers).
- Files: `R/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs`, `R/🔑️content-hash/🦀️.rs`, `RO/🔲️pixel-publication/🦀️.rs`.
- Measure: Rust bench of a 2048-point stroke commit on a 4000 x 4000 layer: time and allocated bytes (heap profiler), before and after. Note [E] of 64 MB clone + 64 MB hash input + 64 MB inverse per commit.

### 6. Undo history retains a full old layer image per edit [S; E 64 MB]
- Why: `inverse-and-absorb` re-inserts the released asset as a full clone (`R/🧬️schema/🔺️diff/🧮️inverse-and-absorb/🦀️.rs:136-138`).
- Fix: store the inverse as a tile diff (only changed tiles' old pixels), not whole assets. Share unchanged tiles by content key.
- Files: `R/🧬️schema/🔺️diff/🧮️inverse-and-absorb/🦀️.rs`, `R/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs`.
- Measure: Rust bench counting bytes held after N strokes, before and after.

### 7. Stroke tick cost grows with stroke length [S]
- Why: `continue_stream` clones the whole leaf per tick (`R/…/🖌️paint-stroke/🦀️.rs:205`); `copy_old` copies all points per tick (`…🧵️work/🦀️.rs:61-63`); the leaf is upserted each tick.
- Fix: keep the open stroke in place (move, not clone); append only new points to the transient.
- Files: `R/…/🖌️paint-stroke/🦀️.rs`, `R/…/🖌️paint-stroke/🧵️work/🦀️.rs`.
- Measure: Rust bench of `PaintStrokeWork` steps per tick for 2048 points. Existing `stroke_timing_2000_points_on_2048_squared` in `RO/🧪️tests/stroke-performance.rs:81-96` prints timing with `eprintln` and can be run with the repo bench runner. Not run here.

### 8. Overlay canvas reset and full polyline redraw on every pointer move [S]
- Why: `canvas.width` reset (`P2H/✍️editing/🟦️.tsx:191`); full polyline per move (`:207-212`); gesture array copy in React state (`:357`); `getBoundingClientRect` per move (`:260`).
- Fix: keep one overlay canvas sized on resize only. Draw the new segment incrementally. Keep the gesture in a ref. Coalesce pointer events with `getCoalescedEvents`, and redraw in `requestAnimationFrame`.
- Files: `P2H/✍️editing/🟦️.tsx:186-217, 326-363`.
- Measure: browser Performance panel during a 2000-point stroke: scripting time per frame, and count of `canvas` allocations.

### 9. Camera dispatched to the runtime on every pointer and wheel event [S; H re-render]
- Why: `P2H/✍️editing/🟦️.tsx:340`, `P2H/🟦️.tsx:646`, `:728-736`. If the window viewport config re-renders the composite, it also re-encodes assets (Path 1).
- Fix: move camera locally, dispatch at pointer up or on a rAF-throttled cadence. Keep the viewport out of render-triggering config.
- Files: `P2H/🟦️.tsx`, `P2H/✍️editing/🟦️.tsx`, `R/…/🪟️windows/🖼️composite/🦀️.rs:61`.
- Measure: count `dispatch("setCamera")` and composite `render()` calls during one pan drag (console counter).

### 10. Selection mask rebuilt in JavaScript over every pixel [S; cost unmeasured]
- Why: `P2H/✍️editing/🟦️.tsx:164-185`; `P2H/✍️editing/🟦️.ts:69-81, 109-126`.
- Fix: build the overlay in wasm (the spans are already there) or draw it from the spans with a shader. Avoid expanding to full `w·h` on the JS side.
- Files: `P2H/✍️editing/🟦️.tsx`, `P2H/✍️editing/🟦️.ts`.
- Measure: browser `performance.mark` around the mask effect for a 4000 x 4000 wand selection.

### 11. Eyedropper reads back the whole layer [S]
- Why: `decodeLayer` calls `getImageData` on the full layer (`P2H/✍️editing/🟦️.tsx:80`, used at `:268`).
- Fix: query one pixel from the wasm host or the document asset; no full readback.
- Files: `P2H/✍️editing/🟦️.tsx:64-83, 263-271`.
- Measure: browser timing of one eyedropper click on a 4000 x 4000 layer.

### 12. Export duplicates a full composite and holds raw, PNG and base64 at once [S; E memory]
- Why: `R/✏️editor/📤️export/🦀️.rs` phases 1 to 3 and 4 to 7 (`:68`, `:110`); `ExportData` holds raw and encoded (`🧵️work/🦀️.rs:9`).
- Fix: reuse the retained composite output for export when it is current (same `Revision`). Stream base64 from the encoder without a full PNG buffer.
- Files: `R/✏️editor/📤️export/🦀️.rs`, `R/✏️editor/📤️export/🧵️work/🦀️.rs`, `PX/📷️png/✍️encode/🦀️.rs`.
- Measure: Rust bench of export on 4000 x 4000 x 20 layers, peak RSS and time, before and after.

### 13. Per-pixel stroke sweep scans every candidate segment, no early exit at full coverage [S]
- Why: `PX/✍️editing/🦀️.rs:386-390` loops all `segments` per pixel. The early exit proposed in `dense-brush-sweep-audit-2026-12-13.md` is not in the current source.
- Fix: exit the inner loop when coverage reaches 255. Exact, because the byte cannot grow. Then the tile candidate list from `brush-x-space-throughput.md`.
- Files: `PX/✍️editing/🦀️.rs`.
- Measure: Rust bench of `paint_stroke_in_place` for 2048 points, brush sizes 24 and 256, counting `stroke_segment_coverage` calls.

### 14. Interlaced PNG is fully inflated in one call [S]
- Why: `PX/🔄️scanline-decoder/🦀️.rs:260-268`.
- Fix: stream Adam7 passes through the paged decoder, or accept it for interlaced imports only and document it.
- Measure: Rust bench of decoding one interlaced 4000 x 4000 PNG.

### 15. Per-step ledger construction in the composite loop [H]
- Why: `SP/🧩️compositing/🦀️.rs:159` builds a `RetainedWorkLedger` per step; ledger init is `🌱️value/📋️list/🔗️persistent/🎟️work/🦀️.rs:8`.
- Fix: one ledger per frame, reused across steps (fold into suspect 3).
- Measure: Rust bench of the composite loop with and without per-step ledger construction.

---

## 12. Dated prior notes consulted (ticket folder, not re-run)

- `paint-host-performance-2026-12-06.md`: its claims on composite budget (65536 per frame), no canvas clone on completion, and revision-based no-restart are confirmed in current source (`SP/🧩️compositing/🦀️.rs:9-12`, `:95-100`, `:163-165`). It points at `raster-hot-path-performance-audit-2026-12-06.md`, which I did not read.
- `dense-brush-sweep-audit-2026-12-13.md`: proposes an early exit. Not present in the current code (`PX/✍️editing/🦀️.rs:386-390`). Estimates are from a model, not a run.
- `brush-x-space-throughput.md`: reports a 19.193 s time to first changed artifact for a 2048-point stream on a browser probe. That is an observation from a prior run, not verified here. Its candidate-tile proposal is still a proposal.
- `flatten-latency-audit-2026-12-13.md`: flatten's composite steps per turn (256) are a different code path from the viewer composite (65536 per frame).
- `brush-stall-static-trace-2026-12-08.md`: attributes a save-side stall to canonical JSON writing one byte per item. Outside the raster plugin. Not re-verified.

## 13. Could not determine

- Runtime frequency of render and of `paintStroke` dispatch per tick. The action pipeline was not traced.
- Whether camera changes update the window viewport config and so re-render the composite (suspect 9 [H]).
- GPU image upload behavior per frame in the wgpu/vello path. Cache keying by `Arc` identity was not traced.
- Which of the two commit paths (grant-based vs synchronous `filed`) each pixel mutation uses (Path 5).
- Full details of `layer-tree-apply` (511 lines), `apply-filter` leaf (208 lines), `pixel-source` copy behavior, `RasterStackJob::advance` (`PX/🧩️compositing/🗂️layers/🦀️.rs:174`) and the flood fill internals.
- Actual times and memory. Every magnitude here is an estimate from reading. No timing exists in this audit.
- Save and open through the store (durable group, sqlite): outside the raster plugin and not traced.

## Measurement plan (summary)

- Browser: Performance panel plus `performance.mark` around `syncAll` (`P2H/🟦️.tsx:359`), the overlay effect (`P2H/✍️editing/🟦️.tsx:186`), and mask effect (`:164`). Count `dispatch`, `uploadRasterImageKey` and `renderFrame` per stroke and per pan drag. Poll `renderProgressJson` to time composite completion.
- Rust: benches or tests on a synthetic 4000 x 4000 x 20-layer `RasterSnapshot`, using the fixture helpers from `RO/🧪️tests/stroke-performance.rs`. Targets: `assets_json_from_document`, `upload_raster_image_key`, `CompositeJob` run to completion, `painted`/`filed`, `encode_png`, `paint_stroke_in_place`. Run through the repo bench runner.
- Each suspect above lists its specific measurement. Record date and build identity with each result.
