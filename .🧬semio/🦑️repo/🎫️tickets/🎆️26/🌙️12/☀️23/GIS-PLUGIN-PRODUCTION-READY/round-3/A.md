# 📐️ Worker A: geometry operations in the 2D map editor

## Works (proven on the pure module only)
- Buffer (metres, default 100, 1 to 1 000 000), simplify (metres, default 10), convex hull, centroids, union, intersection, difference (first selected minus the others): holes, touching and identical edges, several parts, antimeridian.
- Grid 0.1 mm in a local equirectangular projection, snap rounding, exact `i128` orientation, stepped `Task`.
- Bounds with bilingual refusals: 20 000 vertices, 2 000 buffer segments, 40 000 noded edges, 256 parts, extent over 180° or at a pole.
- Simplify changes routes/regions in place and keeps rings simple. All others add new features; sources stay. New features take attributes and style of the first selected source (centroids: of their own source).
- Centroid: one per selected route and region; positions are ignored then, and a selection of positions only gives one common centroid.

## Interface
`bufferSelection`, `simplifySelection`, `hullSelection`, `centroidSelection`, `uniteSelection`, `intersectSelection`, `subtractSelection`: command palette, action rail (manifest commands), context menu submenu "Geometry / Geometrie" on a selection (simplify needs a route or region, booleans two regions). Each is one publication (one undo). Retained job with one bounded step per turn, so the framework's progress and cancel apply.

## Files (under `…/✳️any/✏️editor`)
- New: `📐️geometry/🧮️operations/` (`🦀️.rs`, `🔀️overlay`, `✂️simplify`, `🧪️tests` with fixture, Rust and TS tests)
- New: `🎮️commands/🗺️features/🧮️geometry-operations/🦀️.rs`, `🕹️commands-and-retained-jobs/📐️geometry-job/🦀️.rs`
- Own lines in: `📐️geometry/🦀️.rs`, `🎮️commands/🗺️features/🦀️.rs` (mount, refusal chain), `🦀️.rs`, `🕹️commands-and-retained-jobs/🦀️.rs`, `🧭️play-app-editor/🦀️.rs`, `🧾️manifest/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🖱️context-menu/🧫️cases.json`

## Tests
- `rustc --test` on the pure module (editions 2021 and 2024): 2 passed (31 fixture cases; bounds and stepping).
- `shared/vitest.sh …/🧮️operations/🧪️tests/🟦️.test.ts`: 28 passed (polygon-clipping, d3-polygon, d3-geo).
- Scratch run, native `-O`: 20 000 random polygon pairs satisfy union = intersection + both differences; 1 500-vertex route buffer 0.1 s total, worst step 8 ms; 18 000-vertex union 20 to 50 ms.

## Not verified
- **The editor integration has never compiled.** Lane runs failed in the framework (`frozen-axis.rs` missing in the copy, `OriginalHostConfigurationMutation`, `session_admission_wait`) before reaching the GIS crates. Integration code was only re-read against neighbouring signatures.
- Not run: the editor unit tests and context-menu test (updated: 7 commands, wire keywords, menu rows), wasm timing, anything in the browser.
- No Rust test of the command layer itself (attributes, ids, in-place simplify).
- Single boolean merges are one step each: two very large regions can exceed 10 ms in one turn.

## Task 2: holes on the map
- `MapOverlayFeature.holes` (the GIS policy writer emits every stored hole, used by editor and viewer). Drawn with even-odd fill, outlines and marks include hole rings; a point in a hole is outside, hole edges pick; area outlines now include their closing edge in picking and box/lasso queries.
- Vertex handles on holes (Rust host and React host): move, insert, delete; a hole below three vertices is removed. `editVertex` gained `ring` (0 outer, n = nth hole). `feature_screen_json` adds `holes`, drawn by the move preview. New label `ui.map.holeName` (en/de).
- Tests run: vitest picking oracle 33 passed; map host files (shared-editing, editing, touch-pen, interaction, component) 143 passed, incl. 3 new hole cases; `rustc` scratch run of the outline/distance/query functions against the extended picking fixture: 0 mismatches.
- Not compiled or run: all other Rust changes (tiled-map crate, GIS policy, editVertex) and their Rust tests (extended picking, marks, editing and vertex fixtures). No Rust test asserts the policy writer's `holes`. No screen run.
