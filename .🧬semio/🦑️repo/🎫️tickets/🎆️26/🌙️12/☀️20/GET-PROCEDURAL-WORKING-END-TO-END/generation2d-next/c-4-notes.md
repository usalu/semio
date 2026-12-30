# c-4: path reuse in the canvas repaint

Patch `c-4-path-reuse.patch` (`patch -p1 -F0`, on stack A + apply-b list; no stack B patch touches these files; dry run on the live tree applies). Nothing was compiled or run.

## Web (`Canvas2dHost/🎨️paint`)
- `buildScenePath` returns a retained `Path2D` (`♻️path-cache`): keyed by segment array, then by SVG path data; LRU, 4096 paths / 8 MiB of data. Clip paths use it too.
- Paths hold local coordinates only; transform, style, clip and gradient are applied per paint, so they need no invalidation.
- Culling: a path node wholly off the surface is skipped (only `source-over`, no text, no image, no arc; reach = half line width × miter limit). A node culled since mount builds its path when first shown.
- Counter `scenePaths.built`.

## Native (`canvas2d_paint::retained`)
- Flattening, fill trapezoids and stroke polygons retained per (segment content, linear part of the map); two generations, ≤ 2×2048 paths / 2×512k points. Off-window fill/stroke is skipped.
- Counter `retained::built()`.
- Pan: 0 rebuilt. **Zoom rebuilds all**: the flattening step count depends on scale, so reuse would change pixels.
- Retained coordinates are translated, so they may differ from direct ones by float rounding (test tolerance 1e-6 px).

## Laws
Fixture `🧪️tests/🧫️fixtures/♻️path-reuse`; tests `🧪️tests/♻️path-reuse/{🟦️.ts,🦀️.rs}`. To run with the existing paint tests: `🧪️tests/{🎨️paint,🖊️path,🧪️path-paint,🫥️scope-composition}`.

## Not done
- Mask coverage flattening (`canvas_mask_coverage`), gradient pieces and per-layer offscreen compositing still run per frame.
- No pixel comparison was executed.

## Rebase onto B + c0 and review (supersedes the header and "Web"/"Native" above where they differ)
- c0 went live at 07:17 (`applied/c0-speed-baseline.patch`); the patch is now against the live tree. No stack B, c-1 or c-3 patch touches its files.
- One counter mechanism: `scenePaths.built` is gone; a built `Path2D` is c0's `canvas.path`, counted in `♻️path-cache`. The web law reads `globalThis.__semioCounters`. `retained::built()` stays as the Rust laws' own seam (c0-notes).
- Fixed: constructor parameter properties (`erasableSyntaxOnly` rejects them); `Polygons` alias for the stroke cache (`clippy::type_complexity`).
- Native zoom: geometry is retained per half-octave bucket of the map's largest stretch (orientation and shear rounded to 1e-7), flattened at the bucket's scale and scaled down. A zoom within a bucket rebuilds 0; exact at 1, 2, 4…; elsewhere curves are flattened finer than before (never coarser), so wgpu vertex counts differ from a direct flatten. `screenSpace` strokes are re-stroked per zoom (flattening kept). New fixture field `zoomWithin`.
- Invalidation, checked by reading: web keys are the segment array identity then path data (in-host segments are never mutated); transform, style and clip are not cached. Native keys are segment content plus the bucketed linear map; stroke keyed by its geometry, fill by its rule.
- Known limits: web identity hits do not refresh LRU order (matters above 4096 paths); native point bound counts contours only, not retained trapezoids or stroke polygons.
- Check: `apply-c.sh` still lists `2d:c0-speed-baseline` without `?`, so `--check` stops with "missing patch" (scripts not edited). On a scratch copy of the list without that line, `c-1-refresh-scope.patch` is rejected (1 of 8 hunks, generation2d `🧵️retained-commands/🦀️.rs`; not c-4's). Without c0 and c-1: dry run of 38 patches (B, c-3, c-4) passed. Nothing compiled or run.
