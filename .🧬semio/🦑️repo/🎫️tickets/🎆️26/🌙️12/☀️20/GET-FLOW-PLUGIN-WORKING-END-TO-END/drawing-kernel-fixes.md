# Drawing kernel fixes (`🌊️flow/🖍️drawing`)

## Fixed
1. SVG export: shapes carry `transform`, `opacity`, `clip-path`, stroke cap/join/dash; gradients use `gradientUnits="userSpaceOnUse"` with per-node ids; text takes gradient fills and clips; negative content moves the `viewBox` origin.
2. PDF export rewritten: y axis flip, transforms, all segment kinds, fill and stroke colours, both together, stroke width/cap/join/dash, opacity (`ca`/`CA`), clips, linear and radial shadings (alpha ramps via luminosity soft mask), text (Helvetica, WinAnsi).
3. Groups hand down fill, stroke, multiplied opacity and clip. `SceneNode.clip` keeps its shape: one path in node space; several clips are intersected, a node with nothing visible is left out of the scene.
4. `apply_clip` honours the clip drawing's transform and accepts groups.
5. `retain_sync` keeps everything reachable from a live handle.
6. Booleans honour operand transforms, take groups (union of the visible leaves) and curves.
7. Scene bounds cover every node tightly, with transforms.

## Semantics to know
- Inherited paint is evaluated in the child's user space, as in SVG.
- `DrawingScene.width/height` still mean the right and bottom extent from the origin (unchanged JSON shape). Exports derive the negative origin themselves; a canvas painter of the scene JSON still cuts negative content.
- Booleans and `apply_clip` refuse text (`InvalidInput`): the kernel holds no glyph outlines.
- PDF text prints characters outside WinAnsi as `?` (no embedded fonts).
- Text bounds are estimated (no font metrics).

## Tests
- `🧪️tests/🧫️fixtures/scene-style.json` (+ schema): op programs, probe pixels, golden SVG and PDF.
- `🧪️tests/🔬️scene-style/🦀️.rs`: runs the programs; `🟦️.test.ts`: renders the goldens with Skia (`@napi-rs/canvas`) and PDF.js.

## Status: NOT compiled, NOT tested (2026-12-22)
The section "Fixed" describes the applied source changes; none is verified. The run `sh rust-local-test.sh dk-red <manifest> semio-os-flow-drawing` waited over 2.5 h for memory capacity (queue position 6) and never reached the compiler (blocker `g1-m15-174` confirmed). The planned failing-first run therefore never observed the old code.

To finish:
1. `sh rust-local-test.sh dk1 '🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/Cargo.toml' semio-os-flow-drawing`
2. The golden `svg`/`pdf` strings in `scene-style.json` are still empty: `fixture_scenes_export_the_golden_svg_and_pdf` prints one `GOLDEN {name, svg, pdf}` line per case and fails. Copy them into the fixture.
3. `repo test-file` on `🧪️tests/🔬️scene-style/🟦️.test.ts`; only once the pixel probes pass are the goldens validated. Then rerun step 1.
4. `svg-export.json` `expectedSvg` was recomputed by hand for the negative origin.
