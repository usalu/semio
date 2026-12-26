# Open work on the page's drawing (raster-colour, saved before the restart, 2026-12-25)

Measurements: `notes-invert-4mp-6195-2026-12-25.md`. Cause of the uploads: `notes-page-drawing-uploads-2026-12-25.md`. All patches below are against the lost tree `/private/tmp/l2n`; none of them is compiled or run.

## Written, waiting for a build

- `engine-image-identity-on-l2n.patch` (`bb8daf15`): stable image identity, composite advanced for the rest of each frame's 8 ms. Needs an **engine** build. Measure Invert at 4 MP afterwards (`profile/colour/count.ts` counts uploads and long frames, `inv.ts` profiles).
- `filter-draft-preview-retired-on-l2n.patch`, `filter-amount-limits-on-l2n.patch`, `filter-unchanged-and-limit-notice-on-l2n.patch`: given to geometry.

## Partial texture uploads (not started)

Wanted: a finished tile updates only its rectangle, at most one upload per frame, old tiles stay visible until replaced.

1. `RetainedComposite::publish` (`🗺️surface/🎨️paint/🧩️compositing`) copies the finished tiles into `output.pixels` and makes a new `RasterImage`; it would also report the rectangles of tiles `shown..finished`.
2. The GPU session (`🖼️canvas/🎬️scene/🖥️gpu-session`) keeps one wgpu texture per composite size (`Rgba8Unorm`, `COPY_SRC | COPY_DST`), writes each reported rectangle with `queue.write_texture` at its origin.
3. That texture is bound to one long-lived image with vello's `Renderer::register_texture` / `override_image`, and `mark_override_image_dirty` after a write (vello 0.9 then copies texture to atlas on the GPU).
4. The scene command for the composite refers to that image instead of carrying pixels; the canvas-2D fallback keeps the pixel path.

Laws: one changed tile writes one rectangle; one edit of a 4 MP layer writes at most as many pixels as the picture plus one tile border.

## Restarts of the composite

By reading: `RetainedComposite::invalidate` restarts only when view, stack, styles or the referenced images differ; viewport and progress do not. Not counted at run time: count `abandon` calls during one Invert.

## Unidentified

Three `renderFrame` calls of 10.0, 7.5 and 2.5 s per Invert, one engine function (`576`, 18 KB) with `436`, `1006` below it. Needs the named engine build: `notes-named-engine-build-2026-12-25.md`. Measure with the identity patch first.

## Also open

- PNG encoding of the published picture (worker) and decoding (page): raw pixels after `list<u8>` crosses as one typed array (raster-build).
- 4 MP merge down crashes and flatten is refused while saving: `notes-operations-4mp-2026-12-25.md`; needs a shared-store change, no owner.
