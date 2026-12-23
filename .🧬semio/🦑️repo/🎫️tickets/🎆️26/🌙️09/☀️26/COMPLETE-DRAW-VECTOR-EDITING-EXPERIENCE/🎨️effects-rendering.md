# 🎨️ Effects rendering: masks, paints, shadow and blur

## Export and pattern paint, state after the handover to draw-snapping (2026-12-22)

### Failures and gaps first

- **Nothing is compiled or run.** The edited TypeScript only parses (esbuild).
- **PDF** has gone to a separate agent (design below). Until it lands, masks, conic and pattern are refused there and stroke paint is dropped.
- **wgpu text records** (`text`, not used by draw, whose text reaches both hosts as glyph outlines) still take one colour: the gradient midpoint, and the stroke colour for a pattern. React paints them per pixel.
- **wgpu gradients** (linear, radial, conic) are small flat pieces coloured at their centres, not per pixel; overlapping stroke pieces can double an alpha below 1, as solid strokes already do.
- **SVG conic read-back** needs the importer side (ade985947885aad60): the writers put `data-semio-conic="cx cy angle;offset r g b a;…"` (radians, colours 0..1, authored stop order) on the wedge `<pattern>`. A conic with one stop or none is written as a solid colour.
- SVG filter regions are the box of the scope's content, enlarged by the effect's reach (and that of nested effects). Text set as `<text>` is boxed by its glyph outlines.
- SVG `clipPath` is chosen when every matte is an opaque white, unstroked path (or outline glyphs) with normal blend and full opacity; an authored white alpha mask of that kind is written the same way (identical result). Anything else stays a `<mask>`.

### Done

- SVG writers, Rust and TS: native `<pattern>` for pattern paint; conic as 360 flat wedges of 1° plus the exact paint; plain clips as `<clipPath>` (nested groups flattened, node transforms kept); scope effects as `<filter>` (`feGaussianBlur` then `feDropShadow`, sRGB).
- React canvas and wgpu: pattern fill and stroke. wgpu patterns are one repeating quad (`KIND_AFFINE_PATTERN`, unfiltered `textureLoad`), so nearest sampling and no tile limit; wgpu conic fill and gradient and conic strokes are in. Canvas2d raster lane now carries assets used only as patterns.
- Tests written: SVG writer (conic and pattern pixels against the paint sampler; clip and shadow pixels), canvas pattern case, wgpu `🧱️pattern-paint` unit tests.

### PDF, how to finish

Use PDF Pattern colour space for every non-solid paint, fill and stroke alike (`/Pattern cs /Pn scn`, `CS`/`SCN`): shading patterns for linear and radial, tiling patterns for image patterns (the image XObject, with its SMask) and for conic wedges. That covers stroke paint, which `sh` under a clip cannot. Stop alpha needs a soft-mask form as fills have today. The pattern `/Matrix` maps to the node form's space, so it is node transform times pattern transform. Masks: an ExtGState `/SMask` form for the `#mask` scope, which has no plan node, so the parent lookup (phase 2, `case "parent"`) must accept it.


S = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`. State of 2026-12-22.

## Open (failures first)

- Nothing was run; no Rust is compiled.
- librsvg 2.61 blurs much narrower than a Gaussian below a deviation of 2 (an edge pixel gets 222 where a Gaussian gives 178). Our kernel is the true one and matches libvips within 1 level there; an SVG export opened in librsvg therefore looks sharper than the PNG.
- Live preview has no test of its own (Rust only path). Unverified: that a `patchLayers` preview, which emits no mutation, repaints the canvas; that Escape inside the inspector field reaches `canvasEscape`; the preview of a group that has no scope yet.
- React: a scope is cached in its own coordinates only under a translate-and-scale camera; a rotated camera filters every frame. Regions are capped at 8192 pixels per side.
- Rust `CompositeLayer` has no effect: the native path resolves effect scopes in the draw raster job.
- wgpu shadow and blur: agent aaedbb7a1f696e8a1. SVG: afadb27e96d331104. PDF: a3a3576a60ee14d2c.

## Export scale and decorations

Effects scale with the export (they did not before). Stroke widths, dashes, arrowheads, pattern tiles, mask edges and crops already did: scale 2 averaged down equals scale 1 exactly. Found while testing: PNG refused any layer with arrowheads or an inside or outside stroke ("Invalid resolved scene node"), because the decoration arrives as a second node with the same identity. Both rasters now admit that adjacent pair. Test: `📋️prepare/🧪️tests/🔍️scale`.

## Effect cache rule (React and wgpu)

Keyed by content, effect and scale, never camera position. Pan: move the bitmap. Wider than the view: window of the view grown by half a view per side. Zoom: scaled old bitmap, one refilter after 120 ms of rest. Drag preview (`meta.effectDraft`): half resolution.

## Live preview

`patchLayers {preview: true}` stores its operations in `DrawingSession.field_preview` (newest wins); `DrawingGesturePreview.effect` carries them; `view::preview_scopes` rebuilds the reached scopes; `replacement_records` also compares groups, opacity and blend. The inspector sends the preview on change and the plain patch on commit (one undo step). Fields: opacity, blur, shadow colour, opacity, offsets, blur.

## Verification

No repo test, typecheck or build was run. The one fleet run was refused (`no-cut`: no live replica cut for any worker from g1-m10). Rust is not compiled. Checked: edited TS parses (esbuild), scene schemas compile under ajv strict, the 18 prepare fixtures validate.

## Design

- A masked group is always a compositing scope. Its mask source (`compositing.mask.source`, else the first child) is traversed last, inside an extra scope `<group>#mask` with blend `maskAlpha` or `maskLuminance`. These blends keep the backdrop only where the scope covers it. No new plan fields.
- Clip = alpha mask whose source is rewritten to opaque white fill, no stroke, full opacity, normal blend. A hidden or unknown source disables the mask.
- Canvas records of matte nodes carry `matte: true`.
- Picking and bounds: mattes are not content, clipped parts are neither hit nor enlarge bounds.
- Blur and shadow blur are the Gaussian standard deviation, blur and offset are in layer-local units (decision for step 3 and SVG import).

## Step 1: masks

| Surface | State |
| --- | --- |
| Scene plan Rust and TS | done |
| Compositor and PNG raster Rust and TS | done |
| Canvas React | done (`destination-in`, luminance via `getImageData`) |
| Picking and bounds Rust and TS | done, TS test written (unrun), no Rust test |
| SVG writer Rust and TS (now afadb27e96d331104) | `<mask>` + `mask=` (clip is exported as an alpha mask, not `<clipPath>`), no test of its own |
| PDF writer Rust and TS | not done, export of a masked group is refused |
| Canvas wgpu | clips content to the union of the matte outlines (scanline clip); `CanvasLayer.groups` added; fixture test written (unrun) |

## Step 2: gradient, conic, pattern paint

Done: TS plan copy keeps stroke paint and conic/pattern fields; TS raster paints conic, pattern and stroke paint; React canvas paints conic and gradient strokes; schemas admit them. Vector export and pattern on the React canvas and wgpu are with afadb27e96d331104.

## Step 3: shadow and blur

Plan field (stable), on a compositing scope: `effect: {blur, shadow?: {dx, dy, blur, color}}` in document units, `blur` = Gaussian standard deviation. Rust `DrawingSceneGroup.effect: Option<DrawingSceneEffect>`, TS `RasterSceneGroup.effect: CompositeEffect`.

- A layer with effects gets the scope `<id>#effect`. For a leaf it takes the layer's opacity and blend; for a group it sits inside the group scope, so a mask applies after the effect. Clip mask sources carry no effect.
- Order: blur, then the shadow cast from the blurred result, under the content. sRGB.
- Bounds (selection, framing, export) grow by 3 deviations plus offset; picking does not.
- TS compositor: an effect group is composited by a nested job over its enlarged region, filtered by `EffectFilterJob` (`🧩️compositing/✨️effect`, line-resumable; direct Gaussian below deviation 2, else the three box passes of SVG), then drawn as one image. Region limit 2^26 pixels.
- Rust: `compositing::effect::EffectFilterJob` (line-resumable, funded); raster job phases `effectComposite` … `effectPublish`.
- React canvas: scope surfaces get a margin so content outside the view bleeds in; `CanvasEffectCache` keeps the filtered bitmap per scope, scene revision and camera. Without `ctx.filter` a reduced result shows at once and the exact one is filtered in 65536-pixel chunks between tasks.

## Tests to run

- S/`🧬️schema/🎬️scene/📋️prepare/🧪️tests/🔬️unit/🟦️.ts` (new case "clipping mask group" in `🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json`, sharp oracle) and its Rust twin
- `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests/🎭️mask-blend/🟦️.ts` and the compositing tests
- `🧰️framework/…/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🧮️polygon-clipping/🧪️tests/🎭️mask-coverage/🟦️.ts` and the Rust test `mask_coverage_clips_content_to_the_union_of_its_mattes`
- S/`🧬️schema/🎬️scene/📷️raster/🧪️tests`, `🗺️plan-model/🎟️owned/🧪️tests`, `🎨️paint/📋️prepare/🎯️query/🧪️tests`
- S/`🚪️io` SVG and PDF writer tests
- `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/✨️effect/🧪️tests/🟦️.ts` (librsvg oracle)
- the prepare test "document preparation blurs and shadows a layer like an SVG filter" and fixture case "shadow and blur scopes"
- Rust: `effect_filter_matches_librsvg_samples` (framework pixels), `effect_scopes_filter_their_own_region_like_librsvg` (draw raster)
- `🧰️framework/…/📐️Canvas2dHost/🧪️tests/✨️effects/🟦️.ts` (vitest)

## Band painter for large exports (prepared 2026-12-23, nothing applied, no Cargo)

`B` = `🎞️banded-painter/`. `python3 -I 🐍️edits.py [filter|bands|close] [--apply]`; without `--apply` it only checks that every edit matches once (filter 10, bands 76, close 2: all match now).

### 1. Apply first: the blur filter in shipped code (`filter --apply`)

The Rust filter holds `[f64; 4]` per pixel in one buffer, so native PNG export refuses every effect region above 524 288 px (about 1024 × 512). `✨️effect.rs` holds 8 B per pixel, one allocation per row; the TS filter gets the same integer arithmetic. It is independent of the banding. Apply as soon as the draw libraries are clean. Rust uncompiled.

### Failures first

- **`covering_close_grant` cannot be left out, and it is not enough.** Without blur or shadow no painter buffer exceeds 1 MiB at the band heights below, and neither edit of `close` is needed. With blur or shadow the buffers carry the margin and exceed 1 MiB (only small blurs fit: σ ≲ 3 at 4K, σ ≲ 1.5 at 8K at 32 rows).
- **A band's buffers are released inside a worker step, not at its close.** `covering_close_grant` acts only when the driver is closing or retiring. So a large blurred export in bands still stalls when a band is torn down. Two ways out, neither written: the painter keeps its tile, mask and region buffers and reuses them across bands (released once, at close, where `close` covers them), or those buffers are stored in pages. I recommend reuse.
- Where the host's own turn lends only 1 MiB release, covering changes nothing. What it lends was not established.
- The export producer and `DocumentRasterJob` do not forward bands yet. The 4K test therefore drives the painter under the export step's grants, not the export command, and does not encode.
- Nothing Rust was compiled or run.

### 2. Banding the Rust raster job (`bands`)

- `RasterSceneJob::new_banded(input, rows)`; `held_band()`; `take_band() -> (top, RasterImage)` hands the band over; `next_band(emptied_vec)` gives the buffer back, closes the band's painters, samplers, compositors and filters one grant at a time (phase `bandClose`) and starts the next band. Two output buffers exist at most. `new()` is unchanged in behaviour.
- Geometry is not consumed: `PathRasterJob::reclaim()` returns segments, fill and stroke to the node. No clone, no `Arc`.
- Rectangles are computed as for the whole canvas, then clipped with `shape_rows(top, bottom, band, reach)`; effect regions are clamped to band ± (reach + spread).
- Band rows: `max(8, floor8(1 MiB / (4 · width)))` without effects (64 at 3840, 32 at 7680 and 7016); 256 with blur or shadow, stored by the producer in pieces.

### 3. Release limit (`close`)

Both edits raise a backing larger than the policy's 1 MiB only up to what the host lent this turn.

- `👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:68`: while closing, `covering_close_grant(base, policy, worker_step_demands, remaining(retained, spent))`; the turn's receipt grant grows by exactly what was covered.
- `🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs:175`: the same for the retiring stage, ceiling `cx.retained_grant()`.
- Why nobody else's accounting weakens: `covering_grant` never exceeds its ceiling and never goes below the loan (`🏇️mounted-owner/🦀️.rs:35-37`); `covering_close_grant` raises only lanes whose demand exceeds a fresh close batch (`:42-50`); the ceiling is the host's own remaining lend; the receipt carries the grant it was spent under and is checked against it (`♻️retirement/🦀️.rs`, `progress.fits(grant)`); mounted close already does exactly this (`🔌️plugin-app-impl/🦀️.rs:243,247`). Preparation steps are untouched. One side effect: what is left of a covered grant may serve further retirement units of the same turn.
- To check on compile: the stall detector compares the offered grant with the policy and does not count a covered turn.

Encoders: PNG and JPEG need neither edit. WebP and GIF are being paged by the colour session.

### 4. Tests (copied into the tree by `bands --apply`)

- Rust `🦀️banded.test.rs`: the TS fixture painted at 1, 7, 64 rows against one piece; and a 3840 × 2160 paint where every turn gets the export step's grant (64 items, 1 MiB copy, 16 777 216 B capacity, 1 048 576 B release), asserting progress, band order, buffers ≤ 1 MiB and pixels.
- TS `🟦️banded.test.ts`: checked with the edits applied in memory, 0 differing samples at 1, 7, 64 rows.

### Memory

Three full-canvas layers; the right half adds one full-canvas scope with σ 12 blur and shadow (spread 36).

| | plain: rows / bands | peak, MiB | largest buffer, MiB | blurred: rows / bands | peak, MiB | largest buffer, MiB |
| --- | --- | --- | --- | --- | --- | --- |
| 3840 × 2160 | 64 / 34 | 6 | 0.94 | 256 / 9 | 66 | 6.0 |
| 7680 × 4320 | 32 / 135 | 6 | 0.94 | 256 / 17 | 132 | 11.8 |
| 7016 × 4961 | 32 / 156 | 6 | 0.86 | 256 / 20 | 120 | 10.8 |

Peak = two output bands, three layers with masks, and for the blurred case the effect tile, the nested composite and the filter. Every buffer is under the 16 MiB capacity. Without blur the price of small bands is repeated geometry (up to 156 passes over the nodes on A2); inside a blurred scope painting costs +28 % and filtering +56 %.

### Canvas tiles

Not sensible now: the canvas is painted by the browser and wgpu, and the bands cut rows only.


## Round three: rolling blur, producer, order (2026-12-23, nothing applied)

### Order for the prepared edits

Export route (115 edits), then `filter`, then `bands`, then `close` only if needed. `bands` now contains the producer edits and matches only on top of the route; `filter` and `close` match the tree as it is. Checked in memory in that order: 10, 93 and 2 edits, each matching once. The interface of `🐍️edits.py` is unchanged.

### Producer (part of `bands`)

`DocumentRasterJob` gains `set_band_bytes`, `extent`, `take_band`, `next_band`; `RasterCodec` gains `next_row`; the export producer asks for 1 MiB bands for PNG and JPEG, flattens and encodes each and hands the buffer back once the row writer is past it. WebP and GIF keep the whole picture. New canvas-law `export_document_writes_a_3840_by_2160_png` runs the command, the painter and the encoder. The TS twin of the producer is not changed (TS has no grant). `EXPORT_CANVAS_PIXELS` stays at 16.7 Mpx: raising it to 64 Mpx for 8K is one constant in the route's `export_runs` and its twin, with their size tests, left to the colour session.

### Blur and shadow: a rolling vertical pass works exactly

A prototype of the three box passes over a ring of rows, fed in bands of 1, 7, 64 and 300 rows, differs from filtering the whole picture in 0 samples at σ 1, 3, 12 and 21. Held rows: 6, 18, 68, 116. Integer sums make the start of a line irrelevant. So with it nothing exceeds 1 MiB and `close` is not needed.

**It is not written into the painter.** It changes the job's structure, in both languages: a blurred scope keeps its ring across bands, everything inside it is painted `spread` rows ahead of the output band (nested scopes add up), and a shadow keeps `|dy|` further rows. Until then the `bands` set paints blur with margins, its buffers exceed 1 MiB, and a large blurred export stalls when a band is closed. Exports without blur or shadow do not.

| | band rows | plain, MiB | σ 12 blur and shadow, rolling, MiB | the same with margins, MiB | one filter row |
| --- | --- | --- | --- | --- | --- |
| 3840 × 2160 | 64 | 6 | 15 | 66 | 31 KiB |
| 7680 × 4320 | 32 | 6 | 20 | 132 | 61 KiB |
| 7016 × 4961 | 32 | 6 | 19 | 120 | 55 KiB |

Computed from buffer sizes, not measured. Time against one piece: no margin rows are painted or filtered twice, so pixel work is unchanged (margins: +28 % painting, +56 % filtering); node geometry is repeated once per band (34, 135 and 156 bands).

What the host lends per turn was not looked up again: with the rolling pass it no longer matters.

## Round four: the rolling painter (prepared, nothing applied)

### Failures first

- **The Rust rolling painter is not written.** The export runs in Rust, so a large blurred export still stalls there when a band is closed. TS is complete. Since `close` is dropped, nothing else covers that case.
- Nothing Rust was compiled or run. The TS results come from a one-off script with the edits applied in memory, not from the test files; no typecheck.

### Sets and order

`filter` (10 edits and the Rust filter file; matches the tree as it is and goes first), then the export route, then `bands` (93), then `rolling` (10). `close` is removed. `python3 -I 🐍️edits.py [filter|bands|rolling] [--apply] [--json]`.

### TS

`rolling` adds a window of columns and rows that may reach past the canvas, and a `placed` picture, to the raster job, and the new module `📷️raster/🎞️rolling` (`RollingSceneJob`, `RollingFilter`). Each blurred run becomes a stage: its own painter over a window widened by the spread, a rolling filter, and one placed picture per band carrying the scope's opacity and blend. Stages nest.

Compared with one piece at bands of 1, 7 and 64 rows: 0 differing samples for nested blurred scopes (three deep), a shadow cast downwards and upwards, a scope starting and ending inside a band, content beyond the canvas, and opacity with blend modes. Cancel between two turns stops the job. Held filter rows: 32 to 170, depending on the reach and the band height.

### Rust, to write

The same three parts. `RasterSceneJob` needs the window and the `placed` content; the nodes of a blurred run move into the stage's own job (the runs are disjoint and `reclaim` keeps their geometry from band to band, so nothing is cloned); the filter keeps `[u16; 4]` rows, one allocation each, and computes a row from the pass below on demand. Stages are recursive, so hold them as a flat list with parent indices rather than as nested types, which keeps the retirement derive finite.

### The canvas limit that blocks 8K (for the colour session)

`EXPORT_CANVAS_PIXELS = 16_777_216`: `S/🧬️schema/🧮️geometry/🧾️export-runs/🦀️.rs:12` (used at `:92`) and `🟦️.ts:11` (used at `:26`). The painter's own limit (`🔲️pixels/🖼️image/📜️contract/🦀️.rs:4`) no longer applies to banded painting once `bands` is in.

## Round five: refusal instead of a stall (prepared, nothing applied)

- **The Rust rolling painter is still not written**, so there is no Rust comparison test, no blurred 3840 × 2160 export test and no side-by-side review. It is a funded state machine of several hundred lines (nodes moved into stage jobs, rows granted one by one, retirement at any point); written without a compiler it would more likely cost the compile repair than help. Write it once the draw libraries compile, against `🟦️rolling.ts`, with `🔣️rolling.json`.
- `bands` now refuses, before painting, a PNG or JPEG with blur or shadow whose one-piece buffers would not fit a turn: `(width + 2·spread) · (height + 2·spread) · 4 > 16 777 216`, code `drawing.export.raster-effect-size`, notice in English and German. A smaller picture with effects is painted in one piece, as today. `rolling` does not remove the refusal: it is TS only.
- Unchanged and still unsettled: whether the buffers of a one-piece picture above 1 MiB are released cleanly (today's behaviour, not new).
- The refusal has no test. All sets match on top of the current export route list: `filter` 10, `bands` 95, `rolling` 10. The list `raster-encoders.json` that the route names as a predecessor is not in `🧾️edits/`.


## Round six: limits of large pictures (set `bands`, prepared only)

Order: `filter`, export route, `bands`, `rolling` (now 10, 124 and 12 edits).

- Banded jobs (`new_banded`, TS `rows`) without effect scopes composite layer by layer: `BandSurface`
  (Rust `🧩️compositing/🪟️surface`, from `🪟️surface.rs`; TS in `🧩️compositing/🟦️.ts`) holds one buffer per open group.
  Each node's tile is painted, drawn and released before the next. `new` and jobs without `rows` keep the old compositor.
- `max_pixels` therefore counts what is held at once: one tile plus, on first use, the source of an image.
  Decoded assets are bounded by `max_source_bytes`, not summed into `max_pixels`.
- Memory per band: 32 B x width x band rows x (group depth + 1), plus the output buffers and one tile.
  The layer count does not appear.
- `validate_scene_input` and the affine job bound the sides (16,384) only; the band is bounded by the image extent rule.
  The area limit of the export extent is already removed by the colour session's export route.
- Work bound of an export: 1,000,000,000 + 16 x width x height x (nodes + 1), added when the raster stage starts.
- Refusal: `effects_fit` from `export-runs`; `largest_effect_scale` gives the fault `drawing.export.raster-effect-scale`
  with `scale` (its own notice, EN and DE), else `drawing.export.raster-effect-size` as before.
- Fixture `🔣️limits.json`: 100 full-width layers (with nested groups) at 7,680 px, one A0 band (14,043 x 9,933) and
  suggestion rows with nested effects. Tests `🟦️limits.test.ts`, `🦀️limits.test.rs`.
  The 7,680 px test takes about 50 s in node.

Checked in memory with node (not the repo runner, no typecheck): the TS limits and band tests pass; the rolling
comparison shows 0 differing bytes after two extra `rolling` edits for the column window. No Rust was compiled.

## Round seven: all raster formats take bands

The export route's `RasterCodec` now bands WebP and GIF and has its own `next_row()`. The producer edits no longer
touch the codec, call `next_row()` without a width, and ask for bands for every raster format. Edit counts: `filter` 10,
`bands` 123, `rolling` 12. `check-all-plans.py`: every find text occurs as planned, no name defined twice; it exits 1
only because `view-features.json` does not exist yet. The 7,680 px test now paints 2 rows; the previous size is the
ignored benchmark (`SEMIO_BENCH=1` in TS, `--ignored` in Rust).
