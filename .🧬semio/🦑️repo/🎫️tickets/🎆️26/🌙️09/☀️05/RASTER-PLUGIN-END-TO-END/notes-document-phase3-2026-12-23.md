# Document model: canvas, guides, clipping

## Contract

- `RasterSnapshot.canvas {x, y, width, height}` is required. `guides: [{axis: horizontal|vertical, position}]`. Every layer node has `clipping` (default false, omitted when false).
- Mutations: `change-canvas {expected, canvas}` (tag 26), `change-guides {expected, guides}` (27), `change-layer-clipping {layerId, clipping}` (28). Set clipping from the editor with `patchLayer` field `clipping`.
- Whole-document composites (export, `raster_composite_image`, flatten) cover the canvas rectangle. Merge down keeps the union of the two layers' bounds.
- A clipping layer paints atop the alpha of the nearest non-clipping layer below it in the same group. Base plus clipped layers form one group with the base's opacity and blend. A hidden base hides them. A clipping layer with nothing below shows as it is.
- Only pixel layers and groups (or hidden layers) act as a base. Layers flagged clipping above a visible adjustment or mask-blend group composite unclipped.
- The on-screen host applies clipping. It does not crop the display to the canvas.

## Tested (bun)

- Mutations: `change-canvas/🧪️tests/🟦️.ts` 4/4; the Python second implementation accepted all three vectors and board rows.
- Compositor and stack: 78/78, with 9 clipping cases and 5 canvas cases compared against libvips through `sharp`.
- Raster, pixels and surface paint sweep, 96 files: 904 pass, 10 skip, 4 fail (listed below).

## Remaining failures, not from this work

- Fault notices: `raster.paint-tool.invalid`, `raster.gradient.invalid`, `raster.retouch.*` undeclared; `raster.view-aid.invalid` declared but not written.
- `📏️image-storage` test: framework constant.
- `pixels/🧪️testing/🧭️ownership`: compiler argv expectation.

## Unverified

No Rust was compiled or run. New Rust tests: `compositor_clipping_cases`, `raster_stack_canvas_cases_crop_pad_and_clip`, mutation tests under `change-canvas`. Rust test documents that expect layer-sized output now set `canvas`.

## Open for others

- `🌉️codec-bridge` KINDS, `🔮️oracles` and `every_mutation` lack `gradient-fill` and `retouch-stroke`; the canvas/guides/clipping entries follow them.
- Source bytes: `raster-tests` 279,619 (over the 262,144 limit), `raster-editor` 259,221, `raster-model` 255,310, `raster-editor-commands` 251,695.
