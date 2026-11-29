# Catalog Viewer Entries, Terrain Doc and Map Suite (2026-11-29)

## Item 10: viewer entries in the generated s catalog

Root cause: the generated catalog (`✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json`) is the playground catalog. Each row carries the editor app id in `app` (always `#editor`) and models the viewer role only through the optional `viewerPath` field, which the generator reads from `viewer_path` in the crate's `[[package.metadata.semio.playground]]` row. Only `generation3d` declared `viewer_path`. `gis2d` and `gis3d` register viewers in `🌎️hub/🧩️compositions/🌍️gis/🦀️.rs` but declared none, and the same gap existed for every other composition that registers a viewer (cad, flow, norm, raster, space, stdio extensions, ...). It was a missing declaration, not a generator rule dropping rows.

Fix in the generator (generic): `derivedViewerPathV1` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts`. When a row has no explicit `viewer_path` and the composition source (`<composition>/🦀️.rs`, three levels above the crate) registers `.viewer::<semio_s_artifact_<plugin>_<artifact>...>` for the row's artifact, the row gets `viewerPath = /?plugin=<variant>&role=viewer`. An explicit `viewer_path` wins. `parsePlaygroundsForCrate` applies it.

Test: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/👁️viewer-catalog/🟦️.ts` asserts the gismap and gisterrain rows, explicit-path precedence, that every generated catalog row whose composition registers a viewer has a `viewerPath`, and that a row without a registered viewer stays unpublished.

Regeneration: `repo run @semio-tech/plugin-registry:generate --lang=en` was started; the first attempt was cancelled by the capacity gate (host memory short, other cargo builds running). A second run was started in the background. See the status line at the end of this file.

## Item 11: stale terrain doc

`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/GIS-TERRAIN-AND-OVERLAYS-END-TO-END/terrain-editor-product-gaps.md` items 1 and 2 now describe the current code: the pointer-captured `TerrainBrushStroke` in `WorldTerrainLayer` (samples submitted once on release through `onElevationStroke`, cancellation discards) and the 2 to 65 samples per axis signed-millimetre grid.

## Item 13: "17 map tests"

The claim comes from the 2026-08-29 `GIS-MAP-END-TO-END` ticket (`🌙️08/☀️29`, `📓️startup-verification.md` line 11 and `🎫️ticket.json`), a point-in-time count. The suite is the React `TiledMapHost` suite at `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/` (`🧩️component`, `🤏️pinch-gesture`, `🩹️gpu-recovery`, with fixtures under `🧫️fixtures`). Its count has since grown (`desktop-map-pan.md` reports 56 tests across three suites; `map-render-demand.md` reports 59 focused tests), so "17" is stale and not a current number.

## Status at hand-off

Generation was still queued behind the host capacity gate (memory short, other cargo lanes running). Not yet regenerated: `repo run @semio-tech/plugin-registry:generate --lang=en` (log `/private/tmp/claude-501/scr/gen.log`). Then run the new test: `repo test @semio-tech/plugin-registry` (suite `🧪️tests/👁️viewer-catalog`). No cargo was run by this task.
