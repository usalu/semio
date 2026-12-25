# Regions and booleans far from the origin (2026-12-23)

Nothing was compiled. No cargo, no bun. TypeScript was run with `node` 24 on scratch copies; the Rust side is unbuilt and untested.

## Does a national-coordinate model break today? Yes.

House: 10 × 8 m, walls 0.3 / 0.2 m, four rooms of 16.56 m², two door cuts; unrotated and rotated 30°. Live TS `BooleanJob`, with the epsilon formula of `🧱️regions` and the area formulas of regions/BIM rewritten in the harness (there is no TS regions layer). Shapely is not installed; expected values are the closed formulas, and `polygon-clipping` agrees at the origin.

| Offset (m) | Rooms / vertices | Room area error | Door-piece area error | Bounding walls |
| --- | --- | --- | --- | --- |
| 0 | 4 / 4 each | 1e-14 m² | 7e-15 | right |
| 1,000 | 4 / 4 each | 6e-11 m² | 1e-10 | right |
| 2,600,000 / 1,200,000 | 4 / 4 each | up to 5.5e-4 m² | 3.7e-4 | **wrong** (rotated 0°: `024,034,15,136` instead of `0245,0346,1245,1346`) |
| 12,000,000 / 5,000,000 | 4 / 4 each | up to 5.3e-3 m² | 5.5e-3 | **mostly missing** |

The arrangement (topology, vertices) is sound. The absolute shoelace is not: its terms are about 3e12, so the last bit is about 5e-4 m². `🏠️spaces` compares contact areas against `CONTACT_AREA = 1e-7` m² after growing a room by 0.1 mm (`🏠️spaces/🦀️.rs:37-38,271-276`), so walls disappear from `bounding_walls`. The sign of a thin ring can flip the same way, which `regions_from_path` reads as outer against hole.

## The fix (`regions-origin-1223.patch`, `git apply --check` passes on live)

- `BooleanJob` (Rust and TS) arranges an input that reaches beyond 65,536 units around its own origin: per axis the bound nearest to zero, so the subtraction is exact. Edges are moved one per work step and the output is moved back. Every user of the job gets this (draw, brep, regions).
- `🧱️regions`: tolerance from the size of the input (`max(1e-8, size·ε·32, reach·ε·16)`; the last term is the representable spacing the job demands), and `signed_area` measured from the ring's own origin.
- Within 65,536 units the origin is exactly zero: same operations on the same numbers, so results are bit identical.
- Law: fixture `🧱️regions/🧪️tests/🧫️fixtures/📍️origin/🔣️.json`, schema `🧱️regions/🧬️schema/📍️origin/🔣️.json`, at offsets 0, 1,000, ±2,600,000 and 12,000,000; oracle `polygon-clipping`.

Checked: the new TS tests pass (run through a small `node` shim for `bun:test`); all 47 boolean fixture rows give identical output old against new, 46 also identical work counts (the one with coordinates near 1e12 takes extra move steps).

Not checked: Rust compile and tests; `tsc`. `BooleanJob` has two new fields (`origin`, `shift_at`), so tests pinning exact **retirement** turn counts may need new numbers even near the origin.

Files changed:
- `🧰️framework/🔨️modules/◻️2d/🔀️booleans/🦀️.rs`
- `🧰️framework/🔨️modules/◻️2d/🔀️booleans/🟦️.ts`
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🦀️.rs`
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🧬️schema/📍️origin/🔣️.json` (new)
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🧪️tests/🧫️fixtures/📍️origin/🔣️.json` (new)

bim-perf: on a scratch copy with this patch applied, `regions-turns-1223-live-change-only.patch` still reverses and re-applies, so `regions-turns-1223-benchmark.sh` works on top of it.

## Still broken after this patch (BIM and geometry, not touched)

- `📐️geometry/➰️loops/🦀️.rs:49-90` `signed_area` / `centroid` use absolute coordinates. For a 4.6 × 3.6 m room at 2,600,000 / 1,200,000 the centroid formula is off by 3.07 m and 1.42 m. Used by `🧱️wall-layout/🧲️attach/🦀️.rs:317-327,467`; `loops::area` serves explicit rooms (`🏠️spaces`) and IFC export.
- Own absolute shoelaces: `🌡️energy-envelope/🦀️.rs:263`, `🖼️view-linework/🪓️cut/🦀️.rs:19`, `🪑️components/🦀️.rs:228`, `☀️sun/🌑️shadows/🦀️.rs:143`, `✏️editor/🧵️gestures/📐️plane/🦀️.rs:119`, the `create-space` and `set-space` diffs (`:12`).
- Callers of `BooleanJob` with a fixed epsilon or their own magnitude formula (draw paint/decoration) were not reviewed.

## Imports with large offsets today

Paths under `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/` unless said otherwise. `Site` has latitude, longitude, elevation, true north and boundary, but no eastings or northings.

| Import | What happens | Where |
| --- | --- | --- |
| IFC: offset in the site placement | Buildings are taken relative to the site and the site's own position is stored nowhere: the offset is silently dropped (geometry ends up near the origin, georeference lost) | `📥️import/🏗️ifc/🏛️spatial/🦀️.rs:106,120-123` |
| IFC: offset in the building placement | Kept in `Building.origin` | same, `:121-123` |
| IFC: offset in element placements or points | Kept in the geometry, relative to the building | `📥️import/🏗️ifc/🦀️.rs:94-98`, `📖️reader/🦀️.rs:271` |
| IFC: `IfcMapConversion`, projected CRS | Not read (no match in the importer); only true north and site latitude/longitude/elevation | `🏛️spatial/🦀️.rs:79-105` |
| Semio model JSON | Verbatim | `📥️import/🦀️.rs:10-22` |
| Semio mesh/brep hubs | World metres kept: component position is the body's lower corner, mesh points relative to it; hierarchy synthesised at the origin | `🔀️hubs/📥️import/🦀️.rs:33-52` |
| DXF | BIM has **no** DXF import (export only). Other plugins have DXF importers; a grep for insbase/extmin/origin/offset/georef/recenter/translate in them found no recentring | - |
| gbXML | BIM has **no** gbXML import (export only) | - |
| Underlays | BIM has **no** drawing or image underlay; `SnapKind::Underlay` is the storey below | `✏️editor/🧵️gestures/🧲️snap/🦀️.rs:36,273` |

Recommendation: give `Site` a map position (eastings, northings, height, rotation) and have the IFC import move any large offset there, with a note.
