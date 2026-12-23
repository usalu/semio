# React canvas host performance, 2026-12-23 (raster-geometry)

Scope: `🖌️Paint2dHost` (TypeScript). Case: 1500 × 1500 pixels, 20 layers. Numbers are from Bun on the development Mac under memory pressure. Bun is not a browser: no canvas, no GPU, and it does not delay nested timers.

Benchmarks: `performance-react/bench.ts`, `turns.ts`, `preview.ts`. Run each with the repo's `bun <file>`.

Files compared with g1-server and g1-m14 before editing: all identical.

## Audit claims against the current source

| Audit claim | Now |
| --- | --- |
| Overlay canvas reallocated and whole stroke redrawn on every pointer move | Already fixed: resized only on change, drawn once per animation frame, new segment only |
| Stroke points copied into React state per move | Already fixed: kept in a ref |
| Every asset uploaded again when the assets string changes | Already fixed: by digest, 1 upload after 1 changed layer |
| Camera dispatched on every pointer and wheel event | Already fixed: pan dispatches on release, wheel at most once per frame |
| `syncAll` runs on every change | Still runs; document and images are skipped when unchanged. The other calls are plain setters, not measured |
| Assets string parsed several times | Confirmed, fixed |
| Selection mask built pixel by pixel in JavaScript | Confirmed, fixed |
| One eyedropper click reads back the whole layer | Confirmed, fixed |
| Export composites twice | Not true now (by reading): one composite in bands, each band encoded. It is Rust, not measured |

Also found: every work chunk waited on `setTimeout(0)`. Browsers delay nested timers by at least 4 ms.

## Before and after

| Measure | Before | After |
| --- | --- | --- |
| Timer turns to decode one 6.5 MB layer image (eyedropper, clone source, transform preview) | one per chunk, about 790 | 1 (plus 790 message turns), 67 ms in Bun |
| Timer turns to restore a selection | 68 | 1 |
| Timer turns to build the selection overlay | 69 | 1 |
| `restoreSelection` | 95.2 ms | 2.3 ms |
| `selectionSpans` | 92.8 ms | 6.2 ms |
| Selection overlay pixels | 185.9 ms | 13.1 ms |
| Parses of one new assets string (173 M characters) by paint witness and upload | 2 | 1 |
| `base64ToBytes`, 20 layers | 101 ms | 21 ms (native `Uint8Array.fromBase64` where it exists, else the old loop) |
| Eyedropper readback | 9,000,000 bytes | 4 bytes |

Estimate, not measured: at 4 ms per delayed timer, the old decode waited about 3 s in a browser for one 6.5 MB image, and each selection step about 0.3 s.

## Changes

- `✍️editing/📥️source/🟦️.ts`: `turnYielder()`. First turn is a timer, later turns are `MessageChannel` messages. Every chunk still yields to the event loop; progress and cancel are unchanged.
- `✍️editing/🟦️.ts`: one chunk loop for selection scans; spans are filled by range; new `paintSelectionOverlay` (moved out of the component).
- `✍️editing/🟦️.tsx`: uses it; `sampleLayer` replaces `decodeLayer`; the clone/smudge source is decoded again only when that layer's image changes.
- `🖼️images/🟦️.ts`: `parsePaint2dAssets`, keeps the last two strings. Used by `🟦️.tsx`, the editing and the transform overlay.
- `✍️editing/🔄️transform/🟦️.tsx`: shared parse.

## Tests

- New: selection overlay against a `sharp` cross convolution, spans across chunk boundaries with cancel (`✍️editing/🧪️tests`, fixture `🧫️fixtures/🐜️selection-overlay`); shared parse (`🧪️tests/🚚️asset-transport`).
- Changed: the color picker case in `🖱️selection-focus`. Its fake canvas answered only for a full-size canvas. It now takes the 1 × 1 crop that `drawImage` asks for and returns that pixel. Same fixture, same expected colour.
- Repo runner: `selection-focus` 83 pass, `navigator-camera` 11 pass.
- `bun test` per file: same as before the change, plus the 3 new tests. `selection-focus`, `navigator-camera`, `space-pan`, `tool-keys` and `ownership` fail there before and after, because they need the repo runner; `space-pan` and `tool-keys` are in no runner config (already noted by their owners).
- Type check of the 4 changed source files found one error (`mime` optional in the transform overlay). Fixed; the check was not run again (13 minutes of waiting for memory and disk).

## Still open

- A soft brush, a clone/heal stroke and a stroke inside a selection redraw the whole path each frame: 12,000 `lineTo` at 2,000 points with hardness 0, against 2 for a hard brush. Changing this changes the preview's look, so it needs its own design (cache finished segments per pass).
- The assets string itself (base64 PNG of every layer, 173 M characters in this case) is built in Rust on every render and parsed once here. Sending only changed images is a runtime change.

## Check in the running editor (raster-build)

Use a 1500 × 1500 document with 20 layers, DevTools Performance open.

1. Color picker: click. The colour changes without a visible wait; no long task.
2. Magic wand on a large area: the outline appears quickly; the progress bar moves; Escape cancels.
3. Clone stamp: set a source, paint. The preview shows source pixels. Paint again after the commit: it uses the new pixels.
4. Move or rotate a layer: the preview appears without a long wait.
5. Brush stroke, hard and soft: record frame times at about 2,000 points; compare.
6. Zoom and pan with 20 layers: count `setCamera` dispatches (one per drag, at most one per frame on wheel).
7. Change brush size with 20 layers: time `syncAll`; no image upload.
8. Firefox and Safari: `MessageChannel` yields keep the interface responsive; `Uint8Array.fromBase64` may be absent (old loop is used).

## Live stroke preview (second round)

### Design

The preview is a canvas the size of the layer, placed over the image with a CSS transform. Each appended point rasterizes only its own segment (brush, eraser, pencil) or stamps (clone, heal, dodge, burn) into a coverage buffer and keeps the strongest coverage per pixel, by the final kernels' rules (`segmentCoverage`, `dabCoverage`, `DabTrail`). One `putImageData` per frame writes the changed rectangle. Opacity and selection coverage are in the pixel alpha. Camera moves only change the transform. Module: `✍️editing/🖌️live-stroke/🟦️.ts`.

`DabTrail`, `dabBox` and `dabCoverage` are now exported from `🔲️pixels/🎛️adjust/🟦️.ts`; `strokeDabs` uses `DabTrail`.

### Cost of one appended point, brush size 200, 1500 × 1500 (Bun, `performance-react/live.ts`, mean of 101)

| Stroke | after 100 points | after 1,000 | after 10,000 |
| --- | --- | --- | --- |
| Hard brush | 0.10 ms | 0.10 ms | 0.10 ms |
| Soft brush | 0.58 ms | 0.58 ms | 0.58 ms |
| Eraser | 0.41 ms | 0.43 ms | 0.40 ms |
| Soft brush in a selection | 0.61 ms | 0.60 ms | 0.61 ms |
| Clone | 0.15 ms | 0.15 ms | 0.14 ms |

Buffers allocated once per stroke: 11.25 MB, 0.2 ms. Before, a soft stroke issued 6 `lineTo` per point of the whole path every frame (12,000 at 2,000 points).

### Parity with the released result (at most 1 level per channel)

Checked for hard brush, soft translucent brush, eraser (over the checkerboard), soft brush in a partial selection (against `paintStroke`, `sharp` composites) and clone (against the Rust-validated expectation of the shared retouch fixture).

Where the preview is not exact:

- Clone over or from partly transparent pixels: the release mixes, a canvas on top can only cover.
- Heal shows the source pixels without tone matching. Dodge and burn show white and black with screen and multiply.
- A layer with locked alpha, or one under other layers or with its own opacity or blend mode: the preview lies on top.
- Smudge is still drawn with canvas arcs. Without a selection only the new ones; inside a selection it still redraws the whole path every frame.

### Changed expectations

- `previewPasses`, `paintStrokePreview` and `redrawsWholePath` are removed. Smudge is `paintSmudgePreview`.
- Soft dab test (`🖌️tools/🧪️tests`): now checks the live stroke exactly and a `sharp` radial gradient within 3. Fixture value at distance 23 changed from 43 to 21: 43 was the six-ring approximation, the kernel ramp `255·(24 − 23)/12` is 21.
- "draws once per frame and only the new segment" (`🖱️selection-focus`): counts `putImageData` and its rectangle instead of `lineTo`.

### Tests

`selection-focus` 83 pass, `navigator-camera` 11 pass (repo runner). Live stroke 6, tools and editing tests, retouch kernel tests: pass under `bun test`.

### wgpu

Prepared, not applied, never compiled: `edits-wgpu-live-stroke-2026-12-23.md`.

### Check in the running editor

1. Soft brush, size 200, a long stroke: frame time stays flat.
2. Paint, release: no visible jump between preview and result (normal, soft, eraser, clone, inside a selection).
3. Zoom, pan and a rotated layer during a stroke: the preview stays on the image.
4. Firefox and Safari: `putImageData` with a dirty rectangle and a 4000 × 4000 layer canvas.

### Time per frame in a browser, before and after

Built-in browser (Chrome 156), 1500 × 1500 canvas, brush size 200, mean milliseconds of one frame with one new point, second of two runs (`performance-react/frame.ts`). Both sides include a 1-pixel readback that forces the drawing to happen. "Before" is a copy of the former path drawing.

| Stroke | 100 points before → after | 1,000 points | 10,000 points |
| --- | --- | --- | --- |
| Hard brush | 0.02 → 0.29 | 0.03 → 0.28 | 0.02 → 0.20 |
| Soft brush | 0.64 → 0.79 | 4.21 → 0.81 | 43.9 → 0.81 |
| Soft brush in a selection | 4.86 → 0.88 | 8.40 → 0.89 | 48.4 → 0.87 |
| Clone | 4.76 → 0.27 | 9.05 → 0.26 | 60.4 → 0.28 |

- A hard brush without a selection is slower than before by about 0.3 ms: the old line drawing was already incremental, but did not match the released pixels.
- The app restarted its point buffer at 2,048 points, so "before" at 10,000 is the old drawing fed a synthetic path, not what the app did there. After a restart the old soft preview cleared and lost the earlier ink.

### Largest difference between preview and released stroke (levels per channel, `performance-react/parity.ts`)

| Case | Largest |
| --- | --- |
| Hard brush | 0 |
| Soft translucent brush, eraser, soft brush in a selection | 1 |
| Clone, opaque destination and source | 1 |
| Clone where destination or source is partly transparent (126 pixels of the fixture) | 253 |

Heal, dodge, burn and smudge previews are approximations and were not measured.

## Third round: retouch preview on the layer's real pixels

This replaces the overlay for clone, heal, dodge, burn and smudge, and the "Where the preview is not exact" items about them.

### Design

- `LiveRetouch` (end of `🔲️pixels/🎛️adjust/🟦️.ts`) runs the released kernels (`BrushJob.extend`, `SmudgeStroke.follow`) on each new stamp only. A heal reads only the stamp's surroundings.
- The layer's exact straight-alpha pixels come from the framework PNG decoder (a browser canvas would round translucent pixels). They are decoded when a retouch tool is selected.
- During a stroke the composite underneath hides the edited layer and everything above it; the preview canvas holds the edited layer's full pixels, and each layer above is its own canvas with its blend mode and opacity (`✍️editing/🖌️live-stroke/🪟️layers`).
- After release the preview starts from its own result while the decode of the new image confirms it.

### Difference to the released stroke (levels per channel)

| What | Largest |
| --- | --- |
| Layer pixels: clone, heal, dodge, burn, smudge (the shared Rust-validated strokes) | 0 |
| Layer pixels: clone onto and from partly transparent pixels | 0 |
| The browser's own compositing of the preview canvas (normal, multiply, screen at 100 % and 50 %) | 1 |

### Time per frame, built-in browser (Chrome 156), brush size 200, 1500 × 1500, mean of 40 (`performance-react/frame-retouch.ts`)

| Stroke | 100 points | 1,000 | 10,000 |
| --- | --- | --- | --- |
| Clone | 0.83 ms | 0.77 | 0.78 |
| Heal | 3.35 | 3.04 | 3.06 |
| Dodge | 0.71 | 0.67 | 0.68 |
| Burn | 0.74 | 0.68 | 0.69 |
| Smudge | 0.90 | 0.91 | 0.96 |

Decoding one 1500 × 1500 layer exactly: 0.8 s (Bun, `performance-react/decode.ts`). Not measured for larger layers.

### What the person sees where it is not exact

- **Stacks the preview cannot rebuild**: the edited layer or a layer above it is in a group, has a mask, is clipped or clips, is an adjustment (above), or has a blend mode the browser lacks. Then only the changed pixels are drawn on top of the picture: layers above appear underneath the change, and a pixel made more transparent does not look so until release.
- **A blend mode other than normal where nothing is below**: the browser blends with the canvas background, the compositor does not. Not measured.
- **Start of a stroke**: until the composite without the hidden layers is drawn, pixels made transparent still show the old picture underneath.
- **Before the decode has finished** (first stroke after picking the tool): no preview until it has, then the whole stroke so far.
- Brush, eraser and pencil still use the overlay of the second round, with its limits (layers above, locked alpha).

### Long strokes

- Brush, eraser, pencil: a stroke past 2,048 points keeps its beginning. The host sends it in parts of one edit (component test: all points are sent, the preview keeps the first pixel); by reading, the edit holds up to 131,072 points. Not run in the app.
- Retouch strokes: the host sent up to 2,048 points in one action. The wgpu host limits this to 120 because the action holds 256 nodes. I could not confirm that the runtime refuses more. React now simplifies the path the same way (shared fit fixture), while drawing, so the preview shows exactly the samples that are sent.

### Tests

`selection-focus` 85 and `navigator-camera` 11 pass (repo runner). Two new component tests: the layer stack of a smudge, and a brush stroke past the cap.

### Check in the running editor

1. Each retouch tool with a layer above in multiply: the layer stays above; release shows no jump.
2. Smudge or clone from a transparent area: the background shows through during the stroke.
3. A group or masked stack: the preview is on top; the result is right.
4. A retouch stroke of several seconds: not refused, the shape survives.
5. First stroke right after picking the tool on a large layer: how long until the preview appears.

## Retouch strokes: limits, release, selection (2026-12-23, last round)

This supersedes the "Long strokes" paragraph about 120 points.

### Limits of one retouch stroke, and what happens at them

| Limit | Value | Where | Host |
| --- | --- | --- | --- |
| Samples | 8,192 (was 2,048) | `🎛️adjust/🧬️schema/🦀️.rs:4`, `🎛️adjust/🟦️.ts:13`, both `maxItems` | both |
| Stamps | 65,536 | `🎛️adjust/🧬️schema/🦀️.rs:6` | both |
| Strings of one action | 16 KiB, so 15 KiB of path | `🖱️ui/🎬️action/🧭️intent-address-and-sequencer/🦀️.rs:15` | wgpu |
| Decoded items of the route | 4,096, so numbers only up to 2,000 samples; longer goes as text pages | `✏️editor/🧵️retained-commands/🦀️.rs:60` | React |
| Raw arguments of the route | 64 KiB, so 48 KiB of path | same line | React |

- Nothing is dropped below seven eighths of a limit. From there, samples within 0.25 px of the path as drawn are removed (each sample simplified once), and the preview is drawn again from what will be sent.
- At the limit even so, the stroke ends there and is applied. React says "Stroke limit reached: the stroke ends here and is applied. Draw another to continue" (German likewise). wgpu has no visible text in the canvas: the preview stops following and the result appears although the button is still down.
- Brush, eraser and pencil stream and have no such end; one edit holds 131,072 points (`paint-stroke/🦀️.rs:46`), beyond which the editor refuses with `raster.paint.stroke-too-long`.

### Preview after release

Both hosts keep the preview until the layer's new image shows. A refused stroke changes no image: React drops the preview on the refusal; wgpu after 180 frames; React also after 1.5 s when the action was accepted and no image changed, and after 5 s without any answer.

### Pixel selection in wgpu

The host already received it (`set_pixel_selection`). Brush, eraser, pencil and retouch previews now clip to it when layer, target and size match.

### Seen while doing this, not fixed

While a brush stroke streams, the runtime already renders the streamed part, and both hosts draw their preview over it: a soft or translucent stroke looks darker during the drag than after release.

## Exact retouch preview in any stack (groups, masks, clipping, adjustment layers)

- Plain stacks keep the canvas-layer preview (`✍️editing/🖌️live-stroke/🪟️layers`). Every other stack composites the changed rectangle again with the document's own compositor (`RasterStackRegions`, pixels `🧩️compositing/🗂️layers`), in 64 px tiles, at most 8 ms a frame (`✍️editing/🖌️live-stroke/🗺️regions`).
- Tests: every tile equals the full composite of the edited document; masked group under multiply and brightness adjustment within 1 level of libvips (contrast 0: libvips rounds between steps and contrast amplifies that to 2); host test in `selection-focus` (86/86).
- Cost at 3000×2000 with four layers (bun): 128 px change 8 ms, 512 px change 69 ms over 9 frames.
- A result pixel that is not opaque cannot cover the old picture underneath, so the first one composites the whole page (about 1.4 s at 6 MP, spread over frames) and then hides the document's picture. Until then those pixels can show the old picture through.
- Not covered: layer or mask views (composite view only), documents with effect layers (the document schema has none).

## Held strokes drawn into their layers

- One drawn buffer per layer or mask with unconfirmed strokes (`✍️editing/📌️pending-layers`): the published picture plus those strokes by the edit's own laws, composited through the document. 64 MiB of drawn buffers in total; above it the layers that waited longest stop being previewed.
- A finished stroke's tiles are composited in 8 ms slices and shown together; the live preview stays until that frame. A retouch stroke starts from the drawn pixels.
- Burst test (20 brush, eraser and clone strokes in 2 s, 500 ms picture delay, one undone, one refused): at most 1 level in every checked frame.
- 1500×1500 in bun under load (release = buffer + all tiles; 60-point stroke): two layers 28 ms (brush 32) and 50 ms (128); masked group, multiply and adjustment 59 ms and 158 ms. Of that the buffer is 3–27 ms in one frame, the rest sliced. Undo of one among 10 strokes: 43–605 ms, of which the replay (about one buffer time per stroke) is in one frame.
- Where the document cannot be composited, the preview stays above the whole picture as before (layers above, blend and clipping ignored; the eraser shows a checker): while a picture is still arriving, a layer above the budget, a gradient on a mask, documents without a canvas.
- Update: the redraw after undo, refusal or a new picture now goes one stroke a frame and swaps in complete; an undone stroke stays visible for those frames. The overlay stays mounted (without input) while content tools are active, so held strokes and remembered edits survive the tool switch.
