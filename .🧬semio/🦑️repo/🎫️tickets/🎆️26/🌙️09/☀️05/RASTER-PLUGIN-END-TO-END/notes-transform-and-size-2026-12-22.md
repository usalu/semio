# Free transform, canvas size, image resize (2026-12-22)

`R` = `🧰️framework/🔨️modules/🔲️pixels/🔁️resample`, `X` as in the implementer brief, `PAINT` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

## Part 1: the kernel crate `semio-framework-pixels-resample` (new, done)

### What existed
- `✍️editing`: whole-image resize (nearest or bilinear, no prefilter when reducing), quarter turns, flips. `source_over` is reused.
- `🎨️sampling/↗️affine`: whole-source retained job, no cubic, no windows.
- `🧩️compositing/📐️frames`: compose and decompose with platform trigonometry. Not used by the kernels.

### API
- `compose(controls) -> matrix`, `invert`, `bounds(matrix, w, h)`, `canvas_offset(old, new, anchor)`, `constrained_side`, `sin_cos_degrees`.
- `ResizeJob::new(source, destination, filter, window)`, `source_rect()`, `step(source, output, units)`, `progress()`, `cancel()`.
- `TransformJob::new(source, matrix, filter, Pixels|Mask, window)`, `source_rect()`, `step(source, mask, output, units)`.
- `drop_floating(base, mask, floating)`: moved selection over the layer with its hole.
- Filters: nearest, bilinear, bicubic (Catmull-Rom), lanczos3.
- Canvas change: `TransformJob` with `[1,0,0,1,ox,oy]`.

### Behaviour
- Colour is filtered premultiplied. Result alpha 0 gives four zero bytes. Nearest, identity resize and exact transforms copy bytes, including hidden colour of transparent pixels.
- Resize renormalises at the image edge (no fade). Transforms treat outside as transparent (antialiased edge).
- Signed-permutation matrices with whole translation are forced to nearest. `compose` rounds the translation of quarter turns and flips, so a turn about a half-pixel centre lands on whole pixels. A pure fractional move is resampled as asked.

### Same bytes on wasm32 and native
Only `f64` `+ - * /`, `%`, `sqrt`, `floor`, `ceil`, `round`, `min`, `max`, `clamp`, `abs` and integers. Sine and cosine are a first-party series with exact quarter-turn reduction. No `libm` call, `f32` or `mul_add` (checked by search). Summation order is fixed and depends only on absolute coordinates. Recorded BLAKE3 digests in `R/🧪️tests/🧫️fixtures/🔣️.json` are asserted by the TypeScript and Rust tests. `RESAMPLE_RECORD=1` rewrites them; the `sharp` tests are what justify the values.

### Test run (`bun test R/🧪️tests/🟦️.ts`): 11 pass, 0 fail
- Schema admits the fixture requests; `tsc --strict` on both TypeScript files is clean.
- Tiles (7 or 8 px) and one-unit steps equal the whole result for every resize and transform case.
- 90/180/270 degrees, both flips and all canvas anchors are byte equal to `sharp`.
- Resize against `sharp` on a gradient (inner area): bilinear, bicubic, lanczos3 max 3, mean below 1; nearest max 9 (one source pixel, tie convention differs).
- Free transform at 2x, 30 and -71.5 degrees, opaque pixels, against `sharp.affine`: bilinear and bicubic max 5, mean 1.2 to 1.7; nearest max 9. `sharp` places its origin differently, so these limits are about one output pixel on the gradient. No `sharp` reference for skew, mask transform, lanczos3 transform or reducing transforms.
- No colour fringe from transparent pixels (resize and rotation). Selection drop within 1 of a `sharp` composite.
- 4000x4000, TypeScript, 128 px tiles: resize to 2000 bilinear 0.17 s, bicubic 0.26 s; rotate 30 bilinear 1.1 s, bicubic 2.4 to 2.9 s; slowest tile 11 ms.

### Not proven
- No Rust was compiled or run: the crate, `R/🧪️tests/🦀️.rs`, digest equality Rust = TypeScript, wasm32, and Rust timing (ignored test `four_thousand_square_runs_tile_by_tile`, run in release).
- No Pillow on this machine; `sharp` is the only oracle.

### Limits
- Resize reduces at most 64x per side per job. A window's source rectangle grows with the reduction: a 128 px window at 64x needs about 8,600 px squared, so callers use smaller windows for strong reductions.
- Transform filters widen at most 16x; stronger reductions alias, and the source rectangle still grows with the reduction. Resize first.
- One resize step never splits a filtered source row.
- A soft (partial) selection moved by identity does not restore alpha exactly (lift then source-over). Commands must treat identity as no change.

### Workspace
`Cargo.toml` members and `📋️build-owners.json` have the crate. `Cargo.lock` needs `semio-framework-pixels-resample 0.1.0` with `semio-framework-pixels`, and dev `semio-framework-hash`, `serde_json`.

## Part 2: raster edits, not started

### 0. First
Compile and test the crate. Then replace `PixelOperation::Resize` (`✍️editing` Rust and TypeScript, `🪄️materialize` `operation_bytes` tag 15 and `extent`) with intents that call this crate.

### 1. Model and mutations

| Feature | Mutation | Payload | Replay | Undo | Two users |
| --- | --- | --- | --- | --- | --- |
| Free layer transform, flip | existing `change-layer-transform` | `layerId, expected, transform` | sets the matrix; no pixels | swaps the two | second writer refused with `TargetMismatch`; the client recomputes from the new value and asks again |
| Canvas size | new `change-canvas` | `expected, canvas{x,y,width,height}` | sets the canvas rectangle; layers and pixels do not move | swaps | same `expected` rule; painting is unaffected |
| Selection transform | new `transform-selection` | `layerId, target, matrix, filter, selection spans` | lift, transform, drop on whatever base it lands on; layer grows to the union of its extent and `bounds` | `set-layer-image` previous value and previous transform (before tiles: prior asset, as `painted_inverse`) | replays on the other stroke, both kept, order decides overlap |
| Image resize | new `resize-document` | `expected canvas, width, height, filter` | every pixel layer and mask to `round(side * ratio)`, translations scaled, canvas set | prior canvas, transforms and images | layer added concurrently is resized if it precedes in history; canvas mismatch refused |
| Layer image resize | existing `transform-image` | `bilinear` becomes `filter` | `ResizeJob` | as today | as today |

- The matrix is recorded as six numbers, never angles. Matrices are computed by the author.
- Canvas: `RasterCanvas{x,y,width,height}` becomes a required snapshot field. The anchor is resolved by the command: `new origin = old origin - canvas_offset(...)`. Export and composite use it instead of the union of layer bounds (`X/🚪️io/🧩️composite-and-media/🦀️.rs` about lines 60 to 90).
- Large span lists use the spill of design slice S9.
- Materialize intents: `Resize{width,height,filter}`, `Transform{matrix,filter,selection}`; per output tile: `source_rect`, `ReadJob`, kernel, `TileWriter`. Extent is stated in the intent.

### 2. Commands
- `transformLayer {layerId, controls}`: `matrix = compose(controls)` applied over the layer's matrix about the pivot in parent coordinates (the layer origin is its centre); emits `change-layer-transform`; identity emits nothing.
- `transformSelection {layerId, target, controls, filter}`: resumable job with preview tiles, progress and cancel, like `🎮️commands/🖼️pixel-edit`; the pixel selection is transformed with `SampleKind::Mask`.
- `changeCanvasSize {width, height, anchor, constrain}`.
- `resizeImage {width, height, filter, constrain}`: job over layers, progress per tile, cancel commits nothing.

### 3. On canvas and keyboard
New tool `transformFree` (key `t`). Box with 8 scale handles, rotation zone outside corners, movable pivot (9 presets), Ctrl-drag on an edge skews. Shift constrains proportions and snaps rotation to 15 degrees. Drag preview is local and ephemeral (the host applies the matrix); Enter or the apply button commits one history step, Escape cancels.

| Key | Effect |
| --- | --- |
| Arrows (Shift) | move 1 px (10 px) |
| Alt + arrows (Shift) | width or height 1 % (10 %) |
| `,` `.` (Shift) | rotate 1 degree (15) |
| Alt + `,` `.` | skew 1 degree |
| `h`, `v` | flip |
| Tab | cycle handle or pivot, announced |
| Enter, Escape | apply, cancel |

Numeric fields mirror every handle. Canvas size and image size are inspector sections (`mod+alt+c`, `mod+alt+i`; check for host conflicts).

| English | German |
| --- | --- |
| Free Transform | Frei transformieren |
| Position X / Y | Position X / Y |
| Width / Height | Breite / Höhe |
| Constrain proportions | Proportionen beibehalten |
| Rotation | Drehung |
| Skew horizontal / vertical | Horizontal / vertikal neigen |
| Flip horizontal / vertical | Horizontal / vertikal spiegeln |
| Pivot | Drehpunkt |
| Apply / Cancel | Anwenden / Abbrechen |
| Canvas Size | Leinwandgröße |
| Anchor | Ankerpunkt |
| Image Size | Bildgröße |
| Resampling | Neuberechnung |
| Nearest / Bilinear / Bicubic / Lanczos | Nächster Nachbar / Bilinear / Bikubisch / Lanczos |

### 4. Files
- `X/🧬️schema/📐️layer-model`, `📸️snapshot` (all five leaves), `🔺️diff`, root schema leaves: canvas.
- `X/🧬️schema/🧬️mutations`: three new folders, `🔄️transform-image` filter, `🦀️.rs` enum, aggregate leaves, `🌉️codec-bridge`. `raster-model` is near the admission limit, so new mutations and commands go into their own crates.
- `X/✏️editor`: `🎮️commands/` (four new, `🦀️.rs`), `🔁️action-bridge`, `🔌️app-assembly` (tool, commands, keys, job classification), `🎭️modes/✏️edit/🦀️.rs` (`RASTER_TOOLS`) and `🛠️tools`, `🖥️app` (job routes, preview), `📌️panels/🔍️inspection` and `🌈️operations`, `🗣️terminology`.
- `X/🚪️io/🧩️composite-and-media`, examples and fixtures (canvas field, by hand).
- `PAINT/🖥️raster-host`, `✍️gesture` (transform gesture), `⌨️keyboard` (`PixelKeyTool`), and its TypeScript twin in the renderer `Paint2dHost`.
- `🧰️framework/🔨️modules/🔲️pixels/🪄️materialize`: intents (coordinate with the tiling owner).
- Tests: one fixture per mutation with apply, inverse, concurrent-pair and `sharp` check.
