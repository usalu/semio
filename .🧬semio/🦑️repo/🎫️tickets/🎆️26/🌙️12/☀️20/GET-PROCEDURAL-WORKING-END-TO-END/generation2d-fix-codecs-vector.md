# SVG and DXF drawing codec fixes (2026-12-22)

## Scope note
The 2D drawing codecs are not under `stdio/🗿️artifacts/{🎨️svg,🖋️dxf}`; they are the serializers/deserializers of `stdio/🗿️artifacts/🧿️semio/.../🖊️drawing/🚪️io`. Those were claimed (nobody held them) and changed there. In `🖋️dxf`: tokenizer and oracle test only. `🎨️svg`: unchanged.

## Verdicts
- TS (passed, `repo test-file`): `🖊️drawing/🚪️io/📤️export/🧪️tests/🟦️.test.ts` (3), `.../🎨️svg/📄retained-document/🧪️tests/🟦️.test.ts` (1).
- Rust: **no verdict, nothing compiled**. `repo fleet run` refused three times with exit 2 (g1-m07, g1-m10: `scheduler status timed out`; g1-m20: shared fleet store held until a consent prompt for network volumes is answered on this Mac).
- Failing-test-first was therefore not demonstrated for any finding; the audit findings were confirmed by reading only.

## Awaiting a Rust verdict
- `semio-s-artifact-stdio-semio-drawing`: `🚪️io/🚫️refusal/🧪️tests/🦀️.rs`
- `semio-s-artifact-stdio-semio-drawing-export`: `🚪️io/📤️export/🧪️tests/🦀️.rs`, DXF and PNG unit tests
- `semio-s-artifact-stdio-semio-drawing-svg-export`: unit and retained-document tests
- `semio-s-artifact-stdio-semio-drawing-import`: SVG and DXF unit tests
- `semio-s-artifact-stdio-dxf`: snapshot text tests
- `semio-s-artifact-stdio-dxf-test-oracle`: `🖋️dxf/🔮️oracles/🧪️tests/🖊️drawing/🦀️.rs` (third-party `dxf` crate reads the golden file)

## Changed behaviour (implemented, Rust unverified)
- SVG: `#rrggbb` with `fill-opacity`/`stroke-opacity`; canvas background written; hidden layers `display="none"`; multi-line text without unitless size keeps its lines; significant spaces preserved. Importer reads `#rgb`, `rgb()`, the opacity properties, default black fill, `display="none"`, the background.
- DXF: y flipped with `$EXTMIN`/`$EXTMAX`; arcs as exact bulges honouring sweep/large_arc; ellipses sampled; one POLYLINE per subpath; TEXT size, rotation, width factor, oblique, mirroring, one entity per line, `\U+XXXX`, `%%%`. Importer flips back, reads bulges and text attributes. Tokenizer keeps spaces in group codes 1 and 3.
- Typed refusal `io::refusal::DrawingExportRefusal` (en+de): notFinite, noCanvas (SVG), colour, strokeWidth, character, textSize (DXF), textTransform (DXF).

## Axis (second step, same day)
- The codec call states the space. `encode_drawing` / `decode_drawing` and the composer rows mean a page (y-down, flipped into DXF and DWG). `encode_world_drawing` / `decode_world_drawing` (dxf, dwg only) mean a world (y-up, coordinates unchanged). Type: `schema::geometry::DrawingAxis`; helper `mirrored_y`.
- DWG was mirrored for page drawings like DXF and now flips too. Native DWG bytes keep no page size, so a page import flips about `extmax`: DXF round trips exactly, DWG shifts vertically by the smallest page `y`.
- Callers changed: GIS dxf and dwg export/import leaves (world calls), GIS drawing-bridge docstring, raster dwg import (`decode_world_drawing`), shooting text snapshot (`canvas.background: None`, one line).

## canvas.background
Read by the PNG rasterizer (full canvas), PDF writer and now SVG. Shooting already paints its shot shape with that colour, so it no longer sets the canvas one. Its docstring above `shooting_scene_to_semio_drawing` still says the SVG writer ignores it (stale, left because only one line was to change).

## Other DXF users checked
- draw plugin export (`🚪️io/📤️export/📦️owned`), layout, puzzle, generation2d: page drawings through `encode_drawing`, correct without change.
- note: does not use this codec. `note/.../📤️export/.../📐️dxf/.../🦀️.rs` writes raw y-down points and `📥️import` reads them raw, so note DXF/DWG is mirrored in CAD (pre-existing; fixing it needs its generator codec and golden `.dxf` fixtures).
- cad reader probes and `stdio/🔮️oracles/🖊️drawing`: use the `dxf` crate only, unaffected.

## Not addressed
- SVG import: no paint inheritance from `<g>`, no named/`hsl()` colours.
- DWG text is still written with height 1 and no rotation; PDF text ignores size, transform and newlines (audit A6).
- `print_dxf_document` still writes a newline inside a value raw for producers other than the drawing serializer.
- generation2d editor `svg-file` export and scene importer (audit A7-A11) were not touched.

## Additionally awaiting a verdict after the axis step
- GIS crates that mount the dxf/dwg leaves (`semio-s-artifact-gis-gismap-*`), raster: `raster/.../🚪️io/🧪️tests/🔬️dwg-import/🦀️.rs`, shooting: `shooting/.../🧬️schema/🧪️tests/🔬️unit/🦀️.rs`
- drawing export/import DWG unit tests; new cases in `🚪️io/📤️export/🧪️tests/🦀️.rs` (DWG axis, world round trip)
- No GIS-level round-trip test was added; the world round trip is tested on the drawing codecs.

## Hand merge with g1-m17 (2026-12-22, ~20:05)
Patch: `generation2d-codecs-merge.patch` (g1-m17 state → merged; lock files not included).

- g1-m17 replaced the DXF and DWG drawing serializers, the export `Cargo.toml`, the stdio/semio workspace `Cargo.toml`; an earlier replacement took the DXF text snapshot (added the `📐️drawing` trace reader, dropped the string-space tokenizer fix). No import leaves, tests, fixtures or drawing-model changes came with the serializers.
- Kept from g1-m17: entity colour (nearest ACI), stroke width (DXF POLYLINE 40/41, DWG LWPOLYLINE constant width), `SOLID` for filled triangles/quads, dwg-snapshot-objects dependencies.
- Kept from here: page/world axis, extents, exact bulges, curve sampling, text attributes, typed refusal (now also for DWG).
- Fixed while merging: a stroked circle in DWG came back as five segments (repeated closing vertex), now the two-arc form; DXF import read `SOLID` corners in the wrong order (bowtie).
- Restored: five `semio-framework-2d-*` workspace dependencies and the export crate's `serde_json` / font-catalog dev-dependencies (the PNG text renderer and its tests need them; the workspace did not resolve without them).
- A DXF `CIRCLE` carries the colour but no stroke width (the entity has none).

### Open
- DWG `paths_to_dwg_drawing` ignores `large_arc`: an arc over 180° is written as the minor arc (`stdio/🖊️dwg/…/🧮️geometry/🦀️.rs:414`, not changed here).
- Rust unverified; fleet/Cargo builds are the single submitter's.

## Job 165129-38153 (test compile errors)
- Fixed: svg-export unit test no longer needs the `pack` crate (`export_utf8`/`import_utf8`); `drawing_original_prefix` drives close steps through `OriginalRetirementPump`.
- The four drawing-export errors came from the g1-m17 state; the merged sources and manifests define `dxf_from_drawing`/`dwg_from_drawing` and declare the dwg object crates.
- Open: `✏️s/Cargo.lock` cannot be re-resolved: `✏️s/🧪️tests/💡️declared-inference/📦️packages/🦀️rust/Cargo.toml:99` names `semio-s-artifact-remodel-remodeling-model`, the package there is `…-schema` (not ours).

## DXF r12: g1-m17's 32 "missing" added lines (publication-1222.md §5.1)
Checked line by line against the merged serializer (read only; uncompiled). Nothing to add.

| their lines | behaviour | in our file |
|---|---|---|
| 12-14 | doc: colour, width, SOLID | module doc, reworded |
| 17, 22 | `DrawStyle`, `DxfSolid` imports | present, different order |
| 165-171 | `corners` | `corners`: same corner order, triangle repeats the third; maps through the group matrix and the page/world axis. Narrower on purpose: one subpath only (theirs would also fill across several `MoveTo`s) |
| 179-181, 184-186 | `styled`: SOLID in fill colour, stop when no stroke | `path_entities`, same |
| 192, 195-199 | width `stroke_width * scale` as 40/41 on the polyline | `path_entities`; applied to every subpath polyline |
| 194, 200-204 | circle keeps colour, no width | `path_entities` circle arm |
| 205 | end of `styled` | n/a |
| 237, 242, 245-248, 274 | styles passed down and looked up by name | `collect_entities` `DrawNode::Path` arm and `dxf_from_drawing` |

## Second hand merge (2026-12-22, ~23:55)
Base: the replaced export `🦀️.rs`, DXF r12, DWG ac1024, export and stdio/semio `Cargo.toml`. Uncompiled.
- Taken from the other side: DWG `3DFACE` with invisible edges for filled triangles/quads, face only for a fully transparent stroke, `corners` shared with DWG, DWG written with `encode_r2004_snapshot` (now also for world drawings), its two DWG tests.
- Restored: `encode_world_drawing`, axis, refusals, text/arc behaviour, export codec tests, the five font workspace deps and two export dev-deps (lock entries already present, no refresh needed).
- Fixed in their DWG and DXF tests: `DrawStyle.opacity` (and the `SemioRgba` import for DWG) were missing; the face and `SOLID` expectations now follow the page mirror.
- `generation2d-codecs-merge.patch` renewed against this base; `--check` reports all 12 files present.
- A DWG face is not read back by the DWG import (no path form), so a fill-only shape with a transparent stroke is lost on a DWG round trip.
