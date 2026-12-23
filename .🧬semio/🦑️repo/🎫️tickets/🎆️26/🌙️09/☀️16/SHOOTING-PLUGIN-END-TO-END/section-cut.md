# 🔪️ Section cut

Contract: `clean-drawing-contract.md`, "Section cut". Done: kernel (Rust, TypeScript), React SVG and PNG, Rust exporter, WGPU PNG, schema, commands, inspector, scene view. Open: compile and test the Shooting and world Rust crates.

## Parts
- Kernel: `🔌️host-ports/✂️section-cut` and `📐️projection/🔪️section` (clip with barycentric weights, welded contours per body, loops and trapezoids, segment clip, hatch).
- Union: `🔌️host-ports/🧩️section-union` and `📐️projection/🧩️union` (groups touching cut faces, then unites them with the region kernel in plane coordinates).
- React: `🖋️drawing/✂️section` cuts the baked model and rebuilds the topology; `🔭️view` draws caps, hatch and section lines; `🖼️raster` clips the GPU surfaces.
- Fixture: `IconRenderHost/🧪️tests/🧫️fixtures/🔪️section-cut` (written by `section-cut-fixture.py`, analytic values).

## Choices
- A cut at the plane is the limit of a cut just beyond it: a face in the plane stays, a body standing on it is cut with its footprint.
- A body is capped when its contour closes; dangling and odd parts give lines only.
- `hatch`: `solid` paints the cap in the ink; `none` leaves it blank; `lines`, `cross` draw ink on a blank cap. Ink is `fill`, else half the surface colour. Blank is the background colour, else white; a drawing without fills has no blank path. Spacing 1.5 mm, width 0.75 px at 96 dpi. Pieces narrower than spacing plus section line width are solid ink (`sectionPieces` / `section::pieces`, fixture list `pieces`).
- Touching or overlapping cut faces of one target layer, ink and opacity are one region without inner lines. Faces that differ in layer, ink or opacity stay separate. Gaps of up to twice the section tolerance (1e-6 of the model diagonal) close; corners keep their exact input position. A body cut with one contour that touches no other keeps that contour as it was; the parts of one body are united in the same way.
- Where two faces of one body meet inside its area there is no section line. Double faces outside an area, such as thin sheets, keep theirs.
- Trapezoids split where contours cross, so the even-odd area of a body is exact and the union can rely on it.
- The united areas are kept with the section of the model, so another camera does not unite them again.
- Hatch is clipped to each united area; it runs through former joints.
- Caps occlude lines when the camera is on the removed side; their contours are also region boundaries, else fills leak where walls were. Section lines are never occluded and are drawn from either side.
- SVG order: `fills`, `section-fills`, `section-hatch`, lines, `section-lines`.
- Request: `section` beside `drawing`, `drawing.sectionWidth`.

## Checks
| Command | Result |
| --- | --- |
| `python3 run-typescript-suite.py` | 340 pass (kernel: manifold, ray parity, polygon-clipping; presets: three.js) |
| `python3 native-svg-export-isolation.py` | 29 pass, 1 ignored, before cut faces were united; not run since |
| `python3 native-drawing-fields-validation.py` | 1 pass |
| `python3 🐍️verify-python-oracle.py` | 72/72 |
| `bun test …/🏷️source-layer/🧪️tests/🟦️.test.ts` | 14 pass |
| `python3 section-isolation.py` | 3 pass, 1 ignored (benchmark) |
| `python3 linework-isolation.py` (whole projection crate, with the union) | 39 pass, 2 ignored |
| `bun test --preload raster-agreement-preload.ts …/🤝️raster-agreement/🟦️.ts` | PNG and SVG agree, three house sections |
| `projection-render-port-browser.mjs` | pass |
| `tsc -p raster-tsconfig-host.json` | no errors in touched files |
| `section-real-models.mjs`, `section-sheet.mjs` | house, components, metabolism inspected |

## Timings (cut only, Mac mini beside a cargo build)
| 100k triangles | Rust | TypeScript | longest step |
| --- | --- | --- | --- |
| one sphere | 2.5–3 ms | 8–15 ms | < 1 ms |
| 8333 boxes, all cut | 21–26 ms | 87–130 ms | Rust 0.3 ms, TypeScript 3 ms |

## Limits
- Solids that overlap within one body cancel where they overlap (even-odd per body). Overlapping bodies unite.
- TypeScript misses "well below 100 ms" when thousands of separate bodies are cut.
- One path per united area, not one per layer.
- Bodies that overlap but differ in layer, ink or opacity still cover each other in drawing order.
- A plane change welds the cut model anew; camera changes reuse it.
- `components` has no floor slab, so its plan is white inside.

## Shooting
- `shot.section`, `drawing.sectionWidth` in all schema languages, SQLite (`shooting_section` table), text, binary (`set-shot-section`, tag 35).
- Commands `setShotSection` (`horizontal`, `verticalX`, `verticalY`; `height`) and `clearShotSection`. Fixture `📷️shot/🧪️tests/🧫️fixtures/🔪️section-presets.json`.
- Scene hosts report the model's world box with `registerSourceLayers` (`bounds`); presets refuse until the scene view has reported the model.
- "Lowest floor" is the lowest point of the model. The scene view shows the plane by clipping and capping; there is no plane outline.
- A sectioned shot's WGPU PNG is drawn as vector fills, without textures and shadows.

## Not verified
The Shooting plugin, the world scene announce and the exporter's `🎬️scene` validation of `section` are parsed by `rustc`, not type-checked: no workspace cargo ran.
