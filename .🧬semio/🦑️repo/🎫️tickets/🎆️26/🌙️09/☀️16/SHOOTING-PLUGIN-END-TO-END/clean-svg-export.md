# Clean SVG export (Rust)

Contract: `clean-drawing-contract.md`. Fixture: `IconRenderHost/🧪️tests/🧫️fixtures/🖋️clean-drawing/🔣️.json`, written by `clean-drawing-fixture.py` (its own ray caster and z-buffer).

## Structure (`📤️export/📐️svg`)
`🦀️.rs` orchestration and public API · `🧱️model` view-independent asset model, welded frame, intersections · `✏️candidates` faces, lines, regions, cleanup · `🎥️view` camera · `🎨️paint` shading and colour · `🗂️layers` layer mappings · `🧊️brep-lines` analytic curves · `📝️output` SVG text.

## API
`IconSvgExport::{new, with_model, select(IconSvgParts{background,fills,lines}), take_model, advance, progress, take_svg, cancel, close_step, terminal_is_empty}`; `IconSvgRejected::{fault, take_model, close_step, terminal_is_empty}`; `IconSvgModel::{triangle_count, close_step, terminal_is_empty}`. `project`, `visible`, `expand` removed (no callers).

## Choices
- Table edges are drawn only when their source-layer run is `authored`; creases come from triangles with `creaseAngle`. A mesh without layer runs draws no table edges.
- Each glTF node instance is welded on its own: primitives of one node share a surface, touching instances keep their contact line. The decoder records the instance per primitive range (`World3dSourceLayers::nodes`).
- Side follows the decoder's `double_sided`; it has no back-side-only mode.
- BRep points are glTF frame, mapped `[x,-z,y]` to the mesh frame (tested).
- Transparent sheets come after all opaque target groups (`fills-sheet-{level}-layer-{t}`).
- Region boundaries: an edge or contact bounds fills only if some of it is visible; a hidden verdict is re-checked with the line pulled nearer by twice the depth tie. Contacts are junction boundaries (`add_boundary(points, true)`).
- Seam backings come from `Regions::back` / `take_backings`.

## Verification
- `python3 native-svg-export-isolation.py`: 24 passed, 1 ignored (benchmark).
- Projection crate with `rustc --test -O`: 34 passed, 1 ignored. `regions-isolation.py`: 7 passed, 1 ignored. `raster-drawing-isolation.py`: 5 passed. `glb-schema-harness.py` output compiles (metadata only).
- `CLEAN_DRAWING_OUT=<dir> <test binary> clean_drawing_matches`, then `node clean-drawing-raster-oracle.mjs <repo> <dir>` (flat and shaded/tones fills against a supersampled z-buffer, lines against three.js ray casts): 16 cases, 0 wrong pixels, 0 missing and 0 wrong line samples.

## Real models (`node real-model-rust.mjs <repo> <test binary> <ticket>`, output in `🗑️generated/real-models-rust`)
GLBs are read by the script (z-up frame, layer rule of the decoder), not by the Rust decoder.
- Against React's SVGs (written 16:18): layers, paint counts and backing counts equal. Visible and outline length equal for metabolism and components.
- House: Rust is 0.7 % longer because React frames looser (`Box3.setFromObject` without `precise` on rotated nodes). Scaled to the same frame, visible and outline lines differ by 0 px; house hidden lines have 717 px more in Rust.
- Components hidden lines are 1.9 % longer than in React's SVG.
- Oracle on one framed case per model (600×450): fills 0 / 8 / 0 wrong pixels of about 250 k (metabolism / house / components), shaded 0; missing line samples 4 of 125 k, 64 of 221 k, 0 of 45 k; wrong 0.

## Timings (`<test binary> benchmark --ignored --nocapture`, 1600×1200, load 4–7)
| scene | new export | camera change |
|---|---|---|
| sphere 10k | 34–45 ms | 4–16 ms |
| sphere 100k | 0.35–0.44 s | 33–126 ms |
| city of boxes 10k | 78–89 ms | 40–59 ms |
| city of boxes 100k | 0.81–0.93 s | 0.43–0.64 s |
| thin pins 10k | 83–112 ms | 52–58 ms |
| thin pins 100k | 1.09–1.22 s | 0.84–1.11 s |

Longest slice: 4 ms or less up to 10k and for flat fills and spheres at 100k; 9–14 ms in the shaded 100k city and pins, flat 100k city 5 ms.

## Open
- 500 ms at 100k triangles holds for the sphere only; the dense scenes take 0.8–1.2 s, most of it in `🗺️regions`. 10k is under 100 ms except one run of shaded pins (112 ms).
- Not compiled: the cargo crate and workspace, wasm, preview, scene PNG, shell callers, `🖼️svg-preview` test, the GLB materializer (`nodes:` field).
- TypeScript tests were not run (no `bun`): `📤️svg-export/🔣️.json` (fill now `rgb(55,47,64)`) and the `junctions` input added to the fill-region test.
- The fill-region case `coplanar-tessellations` is only in the JSON, not in `regions-fixture.py`; regenerating would drop it.
- `projected-linework-probe.py` refers to the removed `🧵️linework` and `🪶️silhouette`.
