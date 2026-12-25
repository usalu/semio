# 🧪️ App test of gis2d (map) and gis3d (terrain), React and WGPU

Prepared 2026-12-23 by reading code. Nothing was compiled, run or served. Sources: `📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts` (`serveRootPlaygroundV1`, below "playground"), `♻️activation/🟦️.ts`, the generated dev catalog.

## 1. Chain from source to a running playground

### 1.1 Start

```sh
S_OS_PORT=6040 SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground gis2d react prototype   # map, React
S_OS_PORT=6083 SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground gis3d react prototype   # terrain, React
SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground gis2d wgpu prototype                   # map, WGPU, 6140
SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground gis3d wgpu prototype                   # terrain, WGPU, 6183
```

The React server listens on `S_OS_PORT`, else on a **random free port** (`serve()` in `♻️activation/🌐️serve/🟦️.ts`). The `gis2d-react` and `gis3d-react` entries of `.claude/launch.json` do not set it: set it, or read the printed origin. WGPU takes its port from the catalog row. One playground at a time on this Mac.

Before the first start: `memory_pressure`, no other cargo running, `python3 shared/overwritten.py`, `python3 shared/gap-stage.py` reports 0.

### 1.2 Stages, in order (each is done by the one command above)

| # | Stage | Produces or checks | Fresh rule | Manual command |
|---|---|---|---|---|
| 1 | catalog | `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/` (`🚀️playgrounds.json`, `🔌️plugins.json`, `🦀️catalog.json`, `📣️publication.json`, receipt) | regenerated when the input receipt is stale | `repo ✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts generate` |
| 2 | readmission | components withheld as `stale-channel`: **`gis` and `stdio`** (committed descriptors say app channel 25, host is 27) are compiled, described (rewrites `🧩️component/🔣️.json` and `🛂️.descriptor.semio` in the shared tree) and the catalog is generated again | always while a descriptor channel differs | `repo 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts components describe gis stdio --profile prototype` |
| 3 | run source | immutable checkout snapshot that all compiles read; Cargo locks of the snapshot are settled | per start | none |
| 4 | session | `.cache/b/p/m/browser/prototype/sessions/<variant>` | restaged when absent or stale (only `gis2d` exists today) | none |
| 5 | generated | mounted generated Rust modules that are missing; React runs the entry's generators first | missing only | none |
| 6 | browser wasm tooling (React only) | `browser-wasm` dependencies, binaryen | only if engine bindings or renderer deliveries are missing | none |
| 7 | browser support | preview2 vendor, `🧵️shard` worker, infinite fonts | missing only | none |
| 8 | renderer (WGPU only) | boot scripts, frame worker, renderer boot, UI axes, then the WGPU renderer WASM from the snapshot | receipt of the snapshot digest | none |
| 9 | boot components | `stdio` then `gis` component: cargo `wasm32-wasip2`, describe, JCO transpile into `.cache/b/p/m/browser/prototype/modules/{🗄️stdio,🌍️gis}` (needs first the native-transpile tool and the descriptor emitter) | verdict not `prepared` (section 1.3). React prototype builds one component per pass | `repo run @semio-tech/framework-os-dev:activate-gis2d-react-prototype` (covers 9 and 11) |
| 10 | playground engines | surface WASM `🗺️surface/📦️packages/🦀️rust/🕸️bindings/framework_surface{.js,_bg.wasm,.d.ts}` (**absent today**) | missing files only, never rebuilt because sources changed | `repo run @semio-tech/framework-surface-rs:wasm` |
| 11 | activation | `runtime/<renderer>/<variant>/activation/🔣️receipt.json`; extension copies | when a component was restaged, the session changed or a digest differs | as 9 |
| 12 | renderer engines (React only) | surface, editor, node-graph WASM in `.cache/b/p/m/browser/prototype/wasm-packages/` (only a surface one exists) | missing only | per engine `wasm` target |
| 13 | serve | React: Vite plus local hub (profile `developer`), tile proxy routes; WGPU: static server on 6140/6183 | | |

Engine freshness trap: stages 10 and 12 test only that files exist. After the terrain uv change and the `🗺️surface` changes, delete nothing by hand but check the timestamp of `framework_surface_bg.wasm` against `git log -1 --format=%ci -- 🧰️framework/🔨️modules/🗺️surface`; if older, run the surface `wasm` target. (`integration.md` step 5 calls this the terrain WASM.)

Not part of the playground chain: `gismap`/`gisterrain` standalone workspaces (only tests), `gis` bridge, the `gis2d` native services host.

### 1.3 `SEMIO_DEV_STALE_COMPONENT_POLICY=serve`

Default is `refuse`. With `serve` a component whose sources changed since its build (verdict `stale`) counts as prepared, so stage 9 skips rebuilding it and old WASM is served. It does **not** skip: stages 1, 2 (readmission is driven by the channel number), 5, 7, 8, 10, 12; components that are `unstaged`, `incomplete` or `unattested`; `incompatible` ones (host-guest contract sources changed), which are only warned about or refused.

**Do not use it for this test.** The staged modules of 22 December (channel 26, without `setFeatureProperty` or `terrainMeasure`) predate the features under test.

### 1.4 Lock files

| Lock | Used by |
|---|---|
| `🌎️hub/Cargo.lock` | `gis` and `stdio` components (stages 2, 9). Contains `semio-hub-gis*` |
| `Cargo.lock` (root) | surface, editor, node-graph WASM, WGPU renderer, descriptor emitter (by its `workspace =` path) |
| `🧰️framework/…/🏗️materialization/🦀️native-transpile/Cargo.lock` | native transpile tool (stage 9) |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | artifact tests only |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` | artifact tests only |
| `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` | native bridge, not in the playground |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` | native and MCP host of `gis2d`, not in React or WGPU |

The two hub and root locks date from 23 December 20:41, the artifact locks from 20:56 and 21:01. `integration.md` step 2 (new csv, xml and `geojson` dependencies) must be true for `🌎️hub/Cargo.lock` too; `geojson` was found in the gismap artifact lock only.

### 1.5 Order to run when the code compiles

1. `repo cargo` checks of both artifacts via `shared/gis-cargo.sh` (cheap failure first), then the hub composition.
2. `repo run @semio-tech/framework-surface-rs:wasm`.
3. Stage 2 by hand (the `components describe gis stdio` command of stage 2), so that its failure is not buried in a playground start.
4. Start `gis2d react`, test, stop. Then `gis3d react`, then the two WGPU starts.

## 2. Internet access

| Need | Where | Without internet |
|---|---|---|
| Raster tiles `/osm` → tile.openstreetmap.org | map Image and Combined modes | dev proxy answers from `.🧬semio/🗺️map/osm-tiles` (40 KB today), else the map shows the tile failure notice with Retry; vector overlays and editing work |
| Vector tiles `/vt` → tiles.openfreemap.org | map Vector and Combined modes | cache `.🧬semio/🗺️map/openfreemap-vt` (33 MB, partial), else notice |
| Elevation `/dem` → s3.amazonaws.com/elevation-tiles-prod | terrain documents that use DEM tiles | no cache exists: load notice with Retry and Stop loading. Examples and imported grids carry their own elevations and must still render (verify) |
| Crates, `browser-wasm` tooling, binaryen | first build | fails unless already in the machine caches; be online for the first start |

The proxy remembers 404 for 60 s and other failures for 5 s: wait before Retry. Offline test: turn Wi-Fi off only after the builds (ask the user), or block the three routes in the browser dev tools.

## 3. Checklists

Run each in React, then WGPU. Record pass, fail or not available per line with the renderer. Before starting, open the console and keep it open: no errors is part of every line. Labels are given as English / German.

Terms: **U** = one undo (mod+z) restores the previous state exactly and redo (mod+shift+z) reapplies it.

### 3.1 gis2d map (http://127.0.0.1:6040, WGPU 6140)

**Start and examples**
- [ ] Map opens with tiles, OSM attribution, scale bar, coordinate readout `lat, lon` (5 decimals), legend. Readout follows the pointer (native WGPU: may not repaint on a bare move, record it).
- [ ] Example `demo`: points, routes, regions, one region with a hole. Example `grindelwald-hiking`: stations, summits, trails, areas. Switching replaces the whole map. U.
- [ ] Pan by drag, zoom by wheel, Fit World / Welt einpassen. No stutter; hover highlight follows without lag.

**Draw** (tools `drawPoint`, `drawLine`, `drawPolygon`)
- [ ] Point: one click creates one point. U.
- [ ] Line: clicks add vertices with a preview to the pointer; double click or Enter finishes; Backspace removes the last vertex; Escape cancels and writes nothing. U removes the whole line in one step.
- [ ] Polygon: clicking the first vertex closes it. Fewer than 3 distinct vertices cannot be finished.
- [ ] Snapping: within 10 px of an existing vertex the target is marked and the exact coordinate taken; Alt disables. There is no toggle.
- [ ] Very long line (more than 200 vertices; WGPU more than 160): a message, never a silent loss. Being changed now, record the behaviour.

**Edit vertices** (`editVertices`)
- [ ] With a selected route or region: handles on vertices, smaller ones at midpoints.
- [ ] Drag vertex moves with live preview, one command on release; Escape during drag cancels. U.
- [ ] Drag or activate a midpoint inserts. U.
- [ ] Delete/Backspace on a focused vertex removes it; below 2 (line) or 3 (area) refused with a message.
- [ ] A region hole and altitudes survive an outer ring edit (check by GeoJSON export).

**Move, delete, properties, clipboard**
- [ ] Drag a feature moves it. U.
- [ ] Delete key, context menu and palette Delete Selection / Auswahl löschen remove all selected. U restores all.
- [ ] Inspector: localized kind and layer names, coordinates for routes and regions, counts and bounds; edit label and a property. U.
- [ ] mod+d duplicates with a small offset. Copy, cut, paste (keys and context menu) work, also into another document window. U.
- [ ] Context menu "add here" creates a point, route or region at that place.

**Style**
- [ ] Colour, width (>0), opacity (0..1) in the inspector repaint at once. Empty value removes. `red`, `-1`, `2` are refused with a message. U. Values survive GeoJSON export and import.

**Select and navigate**
- [ ] Click selects; click on empty clears; box and lasso select the right set; Select All.
- [ ] Keyboard on canvas: arrows pan, `+`/`-` zoom, `N`/`P` or PageDown/PageUp step through features (announced), Enter focuses, Escape clears.
- [ ] Focus Feature on a line and an area while zoomed to the world frames the feature.
- [ ] Go To / Gehe zu: a label, an id, `46.624, 8.034`; nonsense gives a message. Camera only, no undo entry. There is no search box on the map.
- [ ] Fit Selection / Auswahl einpassen with a selection and without.

**Measure** (`measure`)
- [ ] Running length; area from 3 points; Escape clears; document unchanged (no undo entry). Check one segment: (46,8)→(47,8) ≈ 111.2 km.

**Layers and display**
- [ ] Toggle each of: Raster, Water, Land, Roads, Buildings, Borders, Labels, Positions, Position Labels, Routes, Regions. Legend follows.
- [ ] Render modes (image, vector, combined), vector style, LOD mode, layer stroke scale change the picture.
- [ ] Layer order cannot be changed: known gap, not a failure.

**Import** (Import Map File… / Kartendatei importieren…, then again by dropping the file on the window)
For each of `samples/map.geojson`, `map.gpx`, `map.kml`, `map.csv`, each way:
- [ ] Drop only: dashed outline while dragging, gone after drop or leave.
- [ ] Features are **added** as one undo step (U), with the labels in the file; umlaut and `&` correct.
  - GeoJSON: 1 point, 1 line (red, width 4), 1 area with hole. GPX: 1 point, 2 routes. KML: point, line, area. CSV: point, line, area; quoted comma intact.
- [ ] Importing the same file twice: record what happens to equal ids (no crash, no silent overwrite).
- [ ] `broken-syntax.geojson`, `broken-latitude.geojson`, `broken.gpx`, `broken.kml`, `broken.csv`: localized refusal with a reason, document unchanged. Every case of `oversized.md`.
- [ ] A `.txt` or `.png` dropped: refused or ignored with feedback; the browser must not navigate away.

**Export** (Export Map File… / Kartendatei exportieren…)
- [ ] GeoJSON, GPX, KML, CSV each download; reimport into an empty map gives the same features (GPX drops areas or converts them: record; GPX assigns new ids).
- [ ] Other exports offered by the shell (JSON, SVG, PNG, PDF, DXF, DWG, TXT): list which appear; each file opens; SVG/PNG show the map content, not an empty page.
- [ ] Empty map export: a file or a clear message.

**Viewer** (`/?plugin=gis2d&role=viewer`)
- [ ] Fit, selection, details, layers, render mode work; no editing tool or mutation is reachable, also not by drop or key.

### 3.2 gis3d terrain (http://127.0.0.1:6083, WGPU 6183)

Tools and keys: `v` Select, `r` Raise, `l` Lower, `s` Smooth, `t` Flatten, `g` Grade Region, `m` Move Position, `d` Measure; `f` Fit; `1`–`4` Elevation, Slope, Aspect, Hillshade.

**Start, examples, camera**
- [ ] Terrain appears with progress (`Loading terrain engine…`), no blank frame left behind.
- [ ] Examples `demo`, Alpine Valley, Volcano Crater load; contour labels readable and not overlapping.
- [ ] Orbit, pan, zoom; `f` and Fit Terrain View / Gelände einpassen. Two windows keep separate cameras.

**Sculpt**
- [ ] Raise, Lower, Smooth: brush outline follows the surface; stroke shows a live preview (being changed) and commits as one step. U.
- [ ] Brush radius, height change and smoothing strength take effect.
- [ ] A very long stroke: applied or refused with a message, never partly lost (being changed).
- [ ] Flatten: drag makes the area one height. U.
- [ ] Grade: by drag (being changed) and on an existing region; holes keep their height. Without a region or grid: message. U.
- [ ] Every other elevation operation listed in the Terrain Data panel changes the grid as named. U.
- [ ] Fill Missing Samples / Fehlende Rasterpunkte füllen after importing `terrain.asc`: the hole at row 3, column 3 gets the shown mean; U brings the hole back. Button absent or disabled without missing samples.
- [ ] Create Flat Grid; Clear Elevation Source (notice `No elevation source is configured.`). U.
- [ ] Exaggeration slider: live; 0 and negative impossible. U.

**Display** (keys 1–4 and the Terrain Display control)
- [ ] Elevation, Slope, Aspect, Hillshade each recolour, legend matches. Flat grid: slope 0, aspect flat colour.
- [ ] Ramps Hypsometric, Grayscale, Viridis: identical colours in React and WGPU.
- [ ] Sun azimuth (default 315) and altitude (default 45): hillshade changes accordingly; per window, not undoable document content.

**Contours, measure, profile**
- [ ] Generate Terrain Contours at 50 m: progress and previews, cancellable; lines on the surface with labels; U removes all. Interval 0 refused; very small interval refused by the 4 096 segment / 512 route limit with a message.
- [ ] Measure one point: elevation. Two points: distance, height difference, slope, min/max, ascent/descent, profile chart; hovering the profile marks the place (React). Escape clears; document unchanged.
- [ ] Across the missing sample: uncovered part reported. WGPU: no typed coordinates, profile table or hover readout (known).

**Overlays**
- [ ] Add Position, Move Position (tool `m`, drag on terrain), Edit Route or Region, Remove, Clear. Each U.

**Import and export** (by dialog, then by drop with dashed outline)
- [ ] `samples/terrain.asc`: replaces the grid (6 × 5), highest ground in the north, one missing sample. U.
- [ ] `samples/terrain-overlays.geojson`: replaces overlays: point, line, area draped on the grid. U.
- [ ] `broken-short-row.asc`, `broken-unsupported.terrain.geojson`, `broken-syntax.geojson`: localized refusal, unchanged. `oversized.md` cases; `side129.asc` succeeds and stays responsive.
- [ ] Export Elevation Grid…: reimport gives equal heights and the NODATA cell. Export GeoJSON Overlays…: reimport equal.
- [ ] Other exports offered (JSON, STL, OBJ, glTF, PLY, LAS, TXT): list which appear and open one mesh.

**Failures and viewer**
- [ ] A DEM tile document with `/dem` blocked: `… terrain tiles could not be loaded.` with Retry and Stop loading; unblocking plus Retry recovers. No shipped example may use tiles: record if unreachable.
- [ ] Viewer (`/?plugin=gis3d&role=viewer`): `f`, `1`–`4`, measure; no mutation reachable.

### 3.3 Both artifacts

**Languages**
- [ ] Restart with `SEMIO_LANGUAGE=de` (or switch in the shell settings): every toolbar name, panel, context menu, palette entry, dialog, refusal, notice, legend, attribution, window title and accessible name is German, "du" form, decimal comma in readouts where numbers are formatted. Back to English: no German left. Note: mutation refusals and some viewer and GeoJSON detail texts are English only (known).
- [ ] Neither language appears as a fallback in the other; no raw keys (`ui.host.…`) or raw ids.

**Theme and narrow window**
- [ ] Light and dark: overlays, handles, draft line, selection, hover, legend, notices, dashed drop outline, brush outline readable; switching needs no reload.
- [ ] 375 × 812 and 768 × 1024: toolbar reachable, panels do not cover the whole canvas, legend and scale bar do not overlap attribution, no horizontal page scroll. Touch: draw, pan, pinch.

**Keyboard only** (no pointer at all)
- [ ] Reach every tool, panel, field and dialog by Tab; focus always visible; Escape leaves; no trap in the canvas.
- [ ] Map: Space places a vertex at the centre crosshair; draw a line and a polygon, finish with Enter; focus a vertex handle, nudge with arrows (Shift 10 px); delete.
- [ ] Import by dialog and export work. Terrain: tool keys and `1`–`4` work; sculpting and placing measure points without a pointer is not specified: record. WGPU: Retry/Stop/Clear are not focusable (known); Tab, Escape, Delete may be taken by the shell (check).

**Two windows of one document**
- [ ] Two windows in the shell (split) and two browser tabs on the same origin: an edit appears in the other at once; camera, selection, tool, render and display mode stay per window.
- [ ] Undo in A after an edit in B: record whose step is undone; no divergence after several alternations.
- [ ] Draft in A survives an edit in B; B deletes the feature A is dragging: A ends cleanly with a message.
- [ ] Reload both: same document. Stop the server for 10 s and restart: window does not freeze, state returns.

**Feel**
- [ ] 1 000 features (the `many.csv` command with 1000): hover, pan, select stay fluid. Long operations show progress and can be cancelled.

## 4. Samples

`shared/samples/`: `map.geojson`, `map.gpx`, `map.kml`, `map.csv`, `terrain.asc`, `terrain-overlays.geojson`, broken: `broken-syntax.geojson`, `broken-latitude.geojson`, `broken.gpx`, `broken.kml`, `broken.csv`, `broken-short-row.asc`, `broken-unsupported.terrain.geojson`; oversized: `oversized.md`. All lie around Grindelwald (8.02–8.06 E, 46.61–46.63 N). Written from the reader code, not yet run through it.

## 5. Open questions for the run

- Whether two browser tabs share one document through the local hub, and how a second shell window is opened.
- Whether WGPU accepts file drops and shows the outline.
- Which non-map-file exports the shell offers in the editor (the audit found JSON only; the hub composes more).
- Whether `stdio` still links under the wasm function ceiling (see the warning in `🕸️dependencies/🧩️runtime/🟨️.mjs`).
