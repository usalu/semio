# 🗺️ gismap — ranked gap list

Consolidated from the area reports in `audit/` (editor, viewer, io, schema, performance, a11y-i18n, tests, tiles). Each entry names the report that carries the file and line evidence. Status: `done`, `open`, `deferred` (with reason).

| # | Severity | Gap | Report | Status |
|---|---|---|---|---|
| 1 | Critical | Add, move, rename, delete have no UI trigger; only the generic palette reaches them | editor C1 | done (add, delete, move, label and properties); not yet checked in the app |
| 2 | Critical | No delete from the UI (no key, no menu, no bulk) | editor C3, H3 | done |
| 3 | Critical | No drag-to-move and no vertex editing | editor C2 | done: drag-to-move; vertex drag, midpoint insert, delete and arrow-key nudge through the `editVertices` tool (`editVertex`, one undo step). React tested, Rust not compiled |
| 4 | High | No validation of coordinates or vertex counts on create/replace/set | schema 1, io 4 | done |
| 5 | High | `deleteFeature` with an empty id removes the newest feature | editor H1 | done (delete requires an id; move and rename keep the newest-entry rule) |
| 6 | High | Inspector is read-only, raw English keys, wrong row label, no coordinates for routes and regions | editor H2, M3; a11y 3, 4 | done |
| 7 | High | Viewer has camera only: no fit, selection, details, layers, render mode | viewer 1, 2, 4 | done |
| 8 | High | No tile attribution, loading or error indication on the map | tiles | done in React and in the native WGPU map (attribution, loading and failure notice with retry); Rust not compiled |
| 9 | High | Overlay geometry re-tessellated on every pan frame | performance 1 | done (overlay scene cached); Rust not compiled yet |
| 10 | High | Hover hit-test linear with allocation on every pointer move | performance 3 | done (grid index for hover, marquee, lasso); Rust not compiled yet |
| 11 | High | Map canvas accessible name is the context-menu title; keyboard users get no feature information; no live region | a11y 1, 2, 10 | done |
| 12 | High | No import from files in the editor; only JSON exportable from the UI; no size limits on imports | io 1–3 | done (import and export of GeoJSON, GPX, KML, CSV); Rust not compiled yet |
| 13 | High | Five TypeScript test files and two Rust crates are never run by a repo target | tests 1, 2 | done (crates and suites registered; `repo run` of the targets not yet run) |
| 14 | Medium | GraphQL/proto mutation schemas do not describe the 18 mutations | schema 2, 3 | done |
| 15 | Medium | Failed commands are silent no-ops | editor M1 | done (coded faults) |
| 16 | Medium | Silent index clamp on create; silent empty inverse on missing target | schema 5, 7 | done |
| 17 | Medium | Bounds inference: `[n,n]` properties counted, altitude vertices dropped, no antimeridian handling; counts and bounds not shown in the UI | schema 8, 9, 14 | done (bounds inference and inspector statistics) |
| 18 | Medium | One example only, no regions in the demo; weak example test; label mismatch between Rust and TypeScript | viewer 5, 9, 10 | done: demo has regions (one with a hole) and a second example `grindelwald-hiking`; TS example tests pass, Rust contract test not run |
| 19 | Medium | Hard-coded English window titles; unknown layer id renders blank; `renameFeature` defaults to English text | a11y 5, 6, 8 | done (window titles come from the localized window kind; unknown layer id shows as itself; no English rename default); Rust not compiled yet |
| 20 | Medium | One mutation costs about four full passes over the descriptor; popup loop calls wasm and parses JSON each frame | performance 2, 4 | popup done; unchanged overlays now keep index and tessellation in the surface (not compiled). The full descriptor is still sent per mutation: open, needs the scene contract change below |
| 21 | Medium | Image export page pad and floor are in degrees; DWG version label mismatch; import error reasons discarded | io 5–7 | done |
| 22 | Low | Missing formats GPX, KML, CSV for gismap | io 9 | done in io and editor; Rust not compiled yet |
| 23 | Low | `panic!` in one-item preparation; `hex_decode` byte slicing | editor H4, io 11 | done |

Thumbnails (viewer 3): no plugin in the repository has an artifact thumbnail mechanism, so there is no framework hook to implement against. Deferred to the coordinator.


## Second pass (user-facing completeness), 23 December

Contract: `editing-contract.md`. "Rust not compiled" means no Rust build has reached the code yet.

| # | Feature | How a user reaches it | Status |
|---|---|---|---|
| 24 | Draw point, line, polygon with live preview, finish, cancel, undo last vertex, keyboard placement | toolbar tools `drawPoint`, `drawLine`, `drawPolygon` | done; React tested, Rust not compiled |
| 25 | Snapping to vertices (Alt disables) | automatic in draw and vertex tools | done; React tested, Rust not compiled. No user toggle: `snap` is always sent as true |
| 26 | Measure distance and area | toolbar tool `measure` | done; React tested, Rust not compiled |
| 27 | Go to coordinates or feature label | command palette `goTo` | done: partial, case and accent insensitive; React map search box with a choosable list; command palette `goTo` frames all best matches. Rust not compiled; no search box in the native map |
| 28 | Fit selection | context menu, palette `fitSelection` | done; Rust not compiled |
| 29 | `focusFeature` on a line or area zoomed out to the whole world (minimum span 64 world units) | context menu, Enter on the map | fixed in `🗺️surface`; Rust not compiled |
| 30 | Style per feature (color, width, opacity) | inspector rows, `setFeatureStyle` | done; surface paints it; Rust not compiled |
| 31 | Duplicate, copy, cut, paste | mod+d, context menu, host clipboard keys | done as GeoJSON; Rust not compiled |
| 32 | Scale bar, coordinate readout, legend | always on the map | done: React tested; coordinates follow the language (`47,37690; 8,54170` in German). Rust not compiled |
| 33 | Layer order | none | done: move up/down (`moveLayer`), legend buttons and Alt+arrows in React, order persisted in window config. Rust not compiled; native legend has no move buttons (command only) |
| 34 | Box and lasso selection, undo, redo, layer visibility | existing | reachable in source; not checked in the running app |
| 35 | Lasso selection had no effect (nothing set `selectionMethod`) | toolbar tool `selectLasso` | fixed in the editor; Rust not compiled. The viewer declares no tools |
| 36 | SVG, PNG, PDF, DWG export not reachable | "Export Map File…" format list | done (new dependency on the drawing PDF export crate); Rust not compiled; 1 MiB export limit not measured on real maps |
| 37 | Toolbar key `p` collided with the map's previous-feature key | Draw Point is now `o` | done |
| 38 | Native map chrome (attribution, status, readout, retry, focused handle) was only painted | accessibility tree nodes | done, not compiled. Credit links only record the request; the WGPU shell must open it (assigned to a coordinator agent) |
| 39 | Touch and pen: finish, close, delete and cancel needed mouse precision or a keyboard; forced colors | button bar, larger targets | done in React; native open; not tried on a device |
| 40 | Frame cost with 10,000 features | n/a | React: hover 17.8 → about 1–4 ms, draw move 12.5 → about 1–2 ms (jsdom, loaded machine) |

Native WGPU limits: credit links do not open yet; no offline notice; a draft holds at most 160 vertices; the shell may take Tab, Escape or Delete before the map (not verified).
Command limits: `drawFeature` is bounded by 8 KiB (about 200 vertices); `editVertex` rewrites the whole list, so very long routes may exceed the 16 KiB publication bound (not checked).

## Needed outside gismap

- `Cargo.lock`: refresh (new dev-dependency `geojson` in the gismap laws package, stdio csv and xml dependencies).
- Hub descriptor `🌎️hub/🧩️compositions/🌍️gis/🧩️component/`: regenerate (new commands, utilities, `grindelwald-hiking` example id).
- `📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`: add `elementSuite("🧭️TiledMapHost", "🖊️editing", "tsx")` and `elementSuite("🧭️TiledMapHost", "🗺️interaction", "tsx")`, else `repo test-file` rejects both files.
- Scene contract `🖱️ui/🎬️scene` (row 20): add to `TiledMapScene` an overlay revision plus a patch lane `{baseRevision, revision, upsert: {layer: [feature]}, remove: {layer: [id]}}`; the host applies the patch when `baseRevision` matches, else asks for the full descriptor.

## Verification runs

- `gis-cargo.sh test -p semio-framework-surface-tiled-map` (21:47): 88 passed, 0 failed, 1 ignored. The ignored test is `overlay_timing_on_ten_thousand_features` in `📍️spatial-index-and-overlay-cache`, marked `#[ignore = "timing report"]`: it prints timings and asserts nothing about them, so it is run by hand only.
- `focus_feature`, `goTo` and `fitSelection` across the antimeridian: the map draws one copy of the world and clamps the camera to it, so such a selection is framed by the whole width with both sides visible. Framing "the short way round" would need world wrapping in camera and painting.
- `gis-cargo.sh`-independent TypeScript (22:32): all `TiledMapHost` test files 191 passed, 0 failed (`shared/vitest.sh`); surface map-editing oracle 2 passed (`bun test`); gismap artifact suites 38 passed (`bun test`, before the search and layer-order changes).
- Lockfiles `✏️s/Cargo.lock`, gismap `Cargo.lock` and `🌎️hub/Cargo.lock` were hand-edited by a subagent to add the drawing PDF export dependency; the lockfile owner should regenerate them.
- The gis-policy `goTo` fixture include path is about 287 characters before `..` resolves: check on native Windows.
- Vitest include list: `interaction`, `touch-pen`, `shared-editing`, `frame-cost` under `TiledMapHost` are not listed, so `repo test-file` rejects them.
