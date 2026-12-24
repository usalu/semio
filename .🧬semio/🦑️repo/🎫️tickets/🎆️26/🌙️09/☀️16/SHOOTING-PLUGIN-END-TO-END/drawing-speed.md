# Live preview speed (3D to drawing)

## Design

- **Pane pump (WGPU):** `svg_panes::advance` runs bounded units round-robin until the caller's `more` refuses or every pane only waits. `pump_icon_svg_preview` grants 3.5 ms (clock read every 16 units, capped by the step deadline; not run when the step context already yields). Raster stays on the pool lane; vector export stays on the interactive thread because mesh lease and asset retirement are owned by the thread-local pane.
- **Stale-while-revalidate:** a pane keeps the last resident raster under status and percent until its successor is resident. A new request cancels the running work and only the newest one is kept. A failed request shows no stale image.
- **Extent:** one uniform scale from the pane's device pixels under the 1 MiB upload budget (262144 px); a resize restarts only when the raster extent changes.
- **React:** a request starts on the next animation frame (a burst computes only the newest); the previous drawing stays, with progress and cancel. The 4 ms yielding of drawing work is `host-ports/🖋️drawing/⏱️slices` (from the drawing rewrite); no second helper was added.
- **Line visibility (Rust and TS):** hierarchical screen grid; each triangle is referenced from at most 4 cells of the level matching its size; depth rejection per cell and per triangle. Public API unchanged.
- **Depth tolerance:** `64 ε × (depth magnitude + conditioning)` instead of an absolute value.
- **Topology (`📐️projection/🕸️topology`, TS `host-ports/🕸️mesh-topology`):** exact-position welding once per mesh, flat adjacency, linear queries. `Edges` silhouettes are mesh edges whose two faces fold to the same side (cycles on a consistently wound closed mesh, no zigzag branches). `Interpolated` returns normal-interpolated contour segments inside faces, plus edge silhouettes where normals are missing or the edge is hard.

## Timings (ms)

Tilted sphere over a ground quad, shared machine, load average 6 to 14.

Old index against new index, same scene:

| | 10k index | 10k classify | 100k index | 100k classify |
|---|---|---|---|---|
| Rust before | 0.8 | 84.5 | 8.1 | 4643 |
| Rust after | 1.3 | 36.9 | 3.7 | 159 |
| Bun before | 12.7 | 269 | 52.7 | 4171 |
| Bun after | 4.4 | 98.6 | 15.0 | 736 |

Committed benchmark (`📐️projection/⏱️bench`, mesh precision, identical counts in both languages), two runs:

| | index | classify | topology build | queries |
|---|---|---|---|---|
| Rust 10k | 0.5 | 29–30 | 1.0–3.2 | 0.2–0.4 |
| Rust 100k | 5.0–5.5 | 228–243 | 17–27 | 2.1–4.0 |
| Bun 10k | 7.0–7.2 | 133–142 | 17 | 5.9–6.9 |
| Bun 100k | 20–22 | 1098–1154 | 120–154 | 21–26 |

Old per-camera welding (`SmoothSilhouettes`), 10k / 100k: Rust 4.3 / 47.6, Bun 19.2 / 169.

## Check without cargo

`projection-isolation.py`, `icon-pane-isolation.py`, `projection-bench-isolation.py`.

## Limits

- Not compiled: mailbox pump, winit call, the `🖼️icon-render` paint code, `IconSvgPreview` with the pane argument and `rasterize`. The pane module was tested against stubs, the extent on its own.
- The `repo` bench target was not run (it needs a cargo build).
- The mesh asset is reopened for each new camera; during a continuous orbit, drawings slower than the camera changes leave the stale image until the camera rests.
- Occluders and lines must come from the same precision: `f32` lines over `f64` faces exceed the tolerance and hide themselves.
- Interpolated contours lie inside faces and can be partly hidden by their own neighbours.

## Follow-up: line candidates on real models

### Hidden triangulation in `house-flat.svg`
- Cause: coincident double layers. 46 house edges and 76 components edges have four faces that are flat on both sides; "three or more faces" always counted as a crease, and winding reported them as silhouettes. The models have no open edges.
- Change (Rust `📐️projection/🕸️topology`, TS `🕸️mesh-topology`, same public API): an edge is now a stretch of a mesh edge together with every face touching it, including collinear sides (T-junctions, split sides) and coplanar faces passing over it. Two opposite half planes are flat, never a line. `edges()` counts stretches; partial stretches are hard.
- Cost: only edges whose own faces lie in one half plane query neighbors (hashed 3D grid, built only if such an edge exists). Bench topology, 10k / 100k triangles: Rust 1–3 / 17–27 ms before, 5.8 / 82 ms now; Bun 17 / 120–154 ms before, 65 / 362 ms now.

### Lines ending inside a plain face in `metabolism-shaded.svg`
- Cause: the edges are real (authored line strips and face borders lying on a face). Vertices have `f32` precision, the visibility tie tolerance was `64 · f64::EPSILON`, so rounding noise decided visibility along the line.
- Change: `DEPTH_TOLERANCE = 2^-28` in Rust `🕶️visibility` and TS `📐️line-visibility`; fixture case "line on a face to single precision".
- The reported pixels (972,350)-(980,433) are off the model in the current orthographic render, so that exact spot could not be checked.

### Segments / length in px (flat style: hidden, visible, outline)
| model | before topology change | after topology change | tolerance A/B on current code: old → new |
|---|---|---|---|
| house | 1495/60134, 556/12518, 190/3158 | 1451/51013, 550/12411, 189/3124 | 1545/51844, 425/12111, 163/2592 → 1545/51805, 426/12150, 163/2592 |
| components | 783/13293, 176/7907, 146/6164 | 710/12907, 176/7907, 146/6164 | 710/12907, 176/7931, 145/6140 → 708/12874, 176/7931, 148/6173 |
| metabolism | 370/30492, 100/10139, 49/2354 | 370/30492, 100/10139, 49/2354 | 377/31257, 76/9771, 35/1956 → 375/30860, 74/10168, 35/1956 |

The difference between the middle and the last column comes from other work on the drawing code made in between.

## Follow-up: translated scenes and topology step time

### Regression `visible-lines 2 !== 5` (`projection-render-port-browser.mjs`)
- Cause: the topology tolerance scaled with absolute coordinates, about 13 units at 2^25.
- Change: tolerances use the edge length and the offset from the mesh's lowest corner; TS cut and contour points are no longer rounded to `f32`. Fixture: three "far from the origin" cases and a double-precision translation test (3 of them fail on the previous kernel).

### Step time
- Edges with faces in one half plane are the only ones that search. Faces are indexed only if they reach those edges (bounding box, then a 32³ occupancy map). The candidate loop is resumable; whole edges are no longer copied into stretch records. `TOPOLOGY_BUDGET` 4096 → 1024.
- The grid level is clamped to the tolerance: a near-degenerate face could otherwise make the cell loop never advance.
- Scripts: `topology-steps.mjs` (Bun), `topology-steps-browser.mjs` (Chromium), `topology-steps.rs`.

100k triangles, total ms / longest step ms (three runs or the last of them):

| mesh | Chromium before | Chromium after | Rust after |
|---|---|---|---|
| closed sphere | 48–75 / 1.9–33.1 | 20–27 / 1.5–3.0 | 8.7 / 0.14 |
| sphere with open seam | 233–245 / 79–84 | 122–136 / 2.5–2.9 | 19.3 / 0.12 |
| closed sphere over an open quad | 125–154 / 3.2–27.1 | 22–25 / 1.5–3.4 | 9.2 / 0.12 |
| open terrain | 130–133 / 2.8–3.4 | 48–50 / 1.7–2.7 | 17.8 / 0.19 |

Bench topology 10k / 100k: Rust 5.8 / 82 → 5.2 / 22 ms, Bun 65 / 362 → 32 / 130 ms.

## Follow-up: 100,000 triangles in half a second

### Changes (Rust and TypeScript alike unless noted)
- Visibility: grid cells keep a depth bound per referenced face, faces are laid out by their footprint in up to 16 cells, and a line walks only cells it crosses. Hidden spans are searched directly instead of through a sorted event list.
- Fill regions: finer shelf levels with footprints; plain arrays instead of sets for junctions.
- Line cleanup: option `hidden`. When hidden lines are not drawn, those that touch no other line are dropped before the expensive phases; a hidden line that touches or crosses another is kept until the end, since it decides where chains join.
- TypeScript: flat number lists (`🧺️flat-lists`) instead of arrays of arrays. Rust: a multiplicative hash (`🔑️hash`) for integer keys.

### React in Chromium, 512 x 512, ms (three repeats, load average 4 to 9)
The first repeat runs on a cold page. Measured before the last change, which touches only section drawings; these scenes have no section.

| 100k triangles | first drawing before | after | new camera before | after | longest block after |
| --- | --- | --- | --- | --- | --- |
| sphere flat | 598, 871, 475 | 307, 260, 219 | 118, 98, 81 | 58, 43, 47 | 6 |
| sphere shaded | 903, 889, 776 | 411, 347, 304 | 483, 398, 371 | 150, 125, 109 | 10 |
| boxes flat | 798, 742, 662 | 470, 402, 376 | 549, 485, 457 | 203, 179, 168 | 18 |
| boxes shaded | 876, 775, 725 | 488, 437, 402 | 591, 546, 524 | 215, 196, 183 | 20 |
| pins flat | 1735, 1285, 1155 | 510, 466, 422 | 1178, 1051, 1068 | 330, 329, 295 | 19 |
| pins shaded | 1545, 1475, 1826 | 553, 478, 444 | 1814, 1752, 2602 | 527, 493, 492 | 20 |

- Over the target of 500 ms: pins on a cold page (510, 553) and one new camera of shaded pins (527).
- Blocks above 16 ms show no script in the profile, so they come from garbage collection or other processes. Not proven.

### Output
`drawing-identity.py` compares the SVG of 14 scenes in 6 styles byte by byte with the original code. Only section drawings differ: by the united cut faces, and in `pins-100000`, where about 31 of 17,500 chains keep a visible edge of about 0.5 px that was lost before.

### Scripts
`react-drawing-benchmark.mjs`, `drawing-identity.py`, `drawing-scenes.ts`; for Rust `drawing-scenes-json.ts` and `native-drawing-identity.rs` with `native-svg-export-isolation.py`.

### Cancelling (Rust)
`OutlineScan::close_step` closes one side per call instead of all at once. A scan with 131 pending steps closes in 1 to 3 calls, wherever it is cancelled. The test `outline_scan_and_cleanup_yield_in_bounded_steps` cancels halfway, because the faster scan can end within the fixed 96 steps used before.

### Rust exporter
- Code: united cut faces (`📐️svg/🍽️cuts`) and the `hidden` option are in the tree, type-checked but never executed. The projection kernels are tested (39 pass).
- Original exporter, one run, first drawing / new camera in ms:

| 100k triangles | flat | shaded |
| --- | --- | --- |
| sphere | 183 / 35 | 274 / 128 |
| city | 508 / 382 | 621 / 529 |
| pins | 679 / 549 | 807 / 767 |

- Open: timings after the change, and the byte comparison of the drawings (`native-drawing-identity.rs`). Both need an optimized test build.
- The exporter is now its own crate, `semio-renderer-wgpu-icon-export-vector` (3245 of 4000 active lines; the remaining export crate has 1455). The split is not compiled yet. `native-svg-export-isolation.py` builds the harness from the new crate root, without the preview; the adapted harness has not run yet.

## Follow-up: pins on a cold page and shaded pins camera (React)

### Changes (TypeScript only, output byte-identical)
- `📐️line-visibility`: the search of one edge is a resumable method (`begin`, then `resume` while a bounded step was not enough) in place of a generator per edge; `classify` stays the generator over it. No nested destructuring and no closure per edge; `splice` only when coverage runs really merge.
- `🖋️drawing/🔭️view`: a segment is classified by a plain call that returns a scan only when its edge needs more than one step, or when outlines are split; one facing buffer for all bodies.
- `🗺️fill-regions`: the ray of `label` looks only at the face's own border when the face has no holes and at most 64 half-edges, else it reads one flat run per cell instead of linked lists; backing ranks are kept per cycle in an array.
- `✂️surface-intersections`: a leaf pair is rejected at the second shared corner; a corner far off in x costs no square root; the second side test allocates nothing before it passes.
- `🖋️drawing/📤️svg`: `coordinate` puts numbers together from integers; `escape` skips strings without special characters.
- `🧺️flat-lists`: `Cells.length`.

### Chromium, 100k pins, 512 x 512, ms: before and after, alternating, one browser per case, 4 rounds of 3 repeats, load average 4 to 8
Medians; "cold" is the first drawing of a fresh browser.

| style | cold before -> after | warm first | new camera |
| --- | --- | --- | --- |
| flat | 511 -> 464 | 444 -> 403 | 333 -> 261 |
| shaded | 574 -> 511 | 536 -> 471 | 539 -> 438 |

`react-drawing-benchmark.mjs pins` afterwards, load 7: flat first 486, 407, 382 and camera 286, 271, 239; shaded first 550, 479, 426 and camera 465, 411, 409. Longest block 21 ms.

### Still over 500 ms
The cold first drawing of shaded pins: median 511 (494 to 523), 550 in the one benchmark run. Flat cold (464) and both camera changes (261, 438) are under, the shaded camera with about 12 % margin. A cold page pays baking, surface contacts and compilation on top of a camera change.

Candidates not done: fill regions in a worker beside the line cleanup; a cheaper bake and pair traversal for surface contacts.

Proof: `drawing-identity.py check` against a baseline written before the changes (all 14 scenes pass); `run-typescript-suite.py` 366 pass; spans of 24,000 random edges equal the old search when a step is cut to 3 units (2.5 million resumptions); `tsc --noEmit --strict` on `🖋️drawing/🟦️.ts` passes. The baseline predates the textured-material change.

## Rust exporter after the split (2026-12-23)

`native-svg-export-isolation.py`: 29 pass, 2 ignored (run separately). `linework-isolation.py`: 41 pass, 2 ignored. Optimized test build, one run, load 6 to 9. First drawing / new camera in ms (`benchmark_clean_drawing`); longest step at most 3.4 ms.

| 100k triangles | flat | shaded |
| --- | --- | --- |
| sphere | 185 / 36 | 240 / 100 |
| city | 366 / 252 | **508** / 419 |
| pins | 377 / 249 | **526** / 393 |

Before (original exporter): city 508/621, pins 679/807 first. Two first drawings remain just over 500 ms.

- `draw_scenes` wrote the identity drawings for all scenes. There is no drawing of the original exporter to compare them with byte by byte.
- `real-model-rust.mjs`: Rust and React agree on layers, paints, backings and line length on nine drawings; only the hidden lines of `components-flat` differ (12906 against 12870 px).
- One stale test fixed: `section-drawing` summed outer and hole loops of united cut faces.
