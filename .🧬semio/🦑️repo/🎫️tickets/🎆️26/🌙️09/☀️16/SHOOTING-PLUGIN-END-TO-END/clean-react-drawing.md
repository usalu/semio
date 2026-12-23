# 🖋️ React drawing exporter on the clean drawing contract

## Structure (`…/⚛️react/🔌️host-ports/🖋️drawing`)

- `🟦️.ts`: `drawIconSvg` (orchestration, model cache)
- `🧊️model`: bake to world triangles, one welded topology per glTF node, authored lines, surface intersections
- `🔭️view`: facet paint, line candidates, occlusion, cleanup, fill regions
- `🎨️paint`, `🗂️layers`, `⏱️slices`, `📤️svg`

## API

`drawIconSvg(scene, camera, request, { stroke, signal?, brep?, cache?: {model, pose}, sections?, progress? })`.
`sections` selects from `ICON_DRAWING_SECTIONS` (PNG composition uses it). Removed: `paintIconDrawing`, `prepareIconSvgMeshes`, `finalizeIconSvgMarkup`, `SVGRenderer` in product code.

## Behaviour to know

- With `SEMIO_brep`: mesh boundaries and creases give no lines, silhouettes only on edges with two faces. glTF line primitives are authored lines and are always drawn (contract). Repo writers emit no line primitives next to `SEMIO_brep`; the ticket GLB generator was aligned.
- Yielding uses `setImmediate`/`MessageChannel`, not `scheduler.yield`: its prioritised continuations starved posted tasks in Chromium.

## Verification

| Check | Result |
| --- | --- |
| `python3 run-typescript-suite.py` | 198 pass, 0 fail |
| vitest `react-drawing-vitest.config.ts svg` | 5 pass |
| vitest `icon-render-camera-vitest.config.ts` | 13 pass |
| `projection-render-port-browser.mjs` (Chromium) | pass |
| strict `tsc` | no errors in touched files; `🎬️scene/📐️math/🧊️brep`, introduction and manifest errors remain |

Not run: `browser-occlusion-probe.mjs`, `browser-export-probe.mjs` (need a running Shooting server; syntax checked only), `🖼️frame-presentation` (its Playwright launch finds no Chromium here).

## Timings (`react-drawing-benchmark.mjs`, Chromium, 512×512, Mac mini, load average 6 to 10)

New drawing / camera change / longest block, milliseconds. 2026-12-22.

| Scene | Before the speed work | After it | Current tree without seam backings | Current tree |
| --- | --- | --- | --- | --- |
| sphere 10k | 125 / 39 / 5 | 117 / 43 / 5 | 135–138 / 40 / 15 | 174–192 / 62–68 / 16 |
| 833 boxes 10k | 382 / 268 / 7 | 152 / 90 / 6 | 156 / 83 / 6 | 163–190 / 89–97 / 6 |
| sphere 100k | 825 / 395 / 172 | 579 / 229 / 9 | 834–886 / 244–384 / 193 | 1030–1063 / 543–736 / 355 |
| 8333 boxes 100k | 4693 / 3998 / 97 | 882 / 589 / 14 | 899–921 / 531 / 7 | 939–991 / 563–589 / 7 |

"After it" was measured before the mesh topology rewrite and the seam backings landed. Targets (100 ms at 10k, 500 ms at 100k for a new drawing) are still missed.

## Speed design

- Line visibility: occluders in typed arrays, cell runs ordered by depth bucket, hidden intervals merged as they are found, and the scan ends once an edge is covered (the Rust twin ends early too).
- Every edge is classified once, for its lines and as a region boundary. A boundary that surfaces hide completely is not handed to the region kernel (margin: twice the region depth tolerance).
- Region kernel: finer surface grid, cells sorted front to back on first use, search ends behind the nearest surface; `addBoundary(points, junction)` lets a segment pass through a surface-contact end within 1.5 grid cells, which closes T-junctions that snapping opened.
- Surface intersections: typed arrays, radix sort on Morton codes, rejection before any allocation.
- Smaller: hashed welding instead of string keys, numeric paint keys, sliced model packing and per-body slices, degree-2 fast paths in cleanup.

## What dominates now

- sphere 100k: seam backings (about 300 ms, one unsliced step in `writeSvg`, 2.3 MB markup instead of 1 MB); mesh topology coverage tests for open edges (`emit`/`cover`/`index`, one step of about 150 ms); surface intersections (200 ms).
- 8333 boxes 100k: line cleanup (about 350 ms), line visibility (about 300 ms), surface intersections (200 ms, all within single boxes), fill regions (200 ms).
- 10k: a cold page; the same page redraws in 40 to 100 ms.

## Worker

The drawing still runs on the interactive thread in slices. It reads a live three.js scene (skinning, morphing, instancing) and a BRep sampler, so a worker needs a serialisable scene between model extraction and drawing, plus an injected worker factory: `Bun.build` and the tests do not bundle `new Worker(new URL(…))` as Vite does. The mesh topology was being rewritten at the same time.

## Open limits

- Silhouettes are exact mesh edges, not interpolated-normal contours.
- Textures do not appear in vector fills; `request.material` replaces `doubleSided`.
- BRep curves are polylines.
- Overlapping translucent regions of different target layers can stack in group order.
- Older ticket diagnostics (`browser-mirrored-drawing.ts`, `mirror-variants.ts`) still import the removed functions.
