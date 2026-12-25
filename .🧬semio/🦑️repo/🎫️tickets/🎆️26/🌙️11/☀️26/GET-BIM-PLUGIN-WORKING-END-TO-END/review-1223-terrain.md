# ⛰️ Review of the terrain inference crate (2026-12-23)

Crate: `~/.frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⛰️terrain`. Reviewed by reading; nothing was compiled and no Rust test ran.

## Fixed

1. **Wrong incircle signs (framework predicate).** `in_circle2d` (`🧊️3d/📐️brep/📸️representation/➡️vector/⚖️predicates/🦀️.rs:334`) bounds its `f64` filter by `4·ε·(|t1|+|t2|+|t3|)` instead of the permanent. A Python replica of it misjudged 8668 of 100000 exactly cocircular rectangles at survey coordinates, so the cocircular tie-break was skipped and incremental could differ from fresh. `tin::circle_side` now uses a permanent bound with an exact `semio_framework_number::Integer` fallback (new path dependency). `orient2d` is still the framework's; its bound holds.
2. **A point insert rescanned every pad** for the new triangle slots (the crate's own `scanned` assertion would have failed). Completed pads now follow the slots and are updated only from the delta.
3. **`progress()` stayed at 0.6** with a pad on a terrain without triangles.
4. **`surface()` near-duplicate points** on boundary cuts: neighbours computed shared cut points with different last bits, leaving cracks in the solid/IFC mesh. Cut points are welded on a 2^-20 m grid, one height per plan position, collapsed faces dropped, triangles in canonical order.

## Tests

- Fixture: 60 `circles` (exact signs by Python `Fraction`; the framework filter replica gets 2 of them wrong). `python3 -I 🧪️tests/🐍️.py` and `--check` pass. `scipy` is not installed here, so the SciPy comparison was skipped.
- Rust (not run): exact circle signs, incremental equals fresh on a 0.1 m grid at survey coordinates, no unwelded surface points.

## Compile check (by reading)

Value and record types (`Point2`, `Point3`, `Vertex`, `Terrain`, `BuildingPad`), `loops::{flatten, Vertex}`, `triangulate(&[Point], &[Vec<Point>])`, `orient2d`, `Integer::{from_i64, pow, mul, add, sub, signum}` and the Cargo path depths match the live tree and the frozen copy. No compile error found. Longest path: 230 characters.

## Cost of a point edit

No step linear in the terrain: point location, cavity, quadtree tiles and pad deltas are local (plus boundary and pad complexity). Degenerate exception: while all points are collinear, the first off-line point triangulates them all in one unit of work, and removing back to a line is linear.

## Known limits (not changed)

- **Pad create/set** rescans all triangles. Acceptable: chunked, with progress and cancellation; triangles out of reach are rejected cheaply.
- **`result()`, `contours()`, `surface()`** walk the whole terrain. Acceptable as on-demand calls bounded by 20000 points; no cheap incremental join exists. Interactive drawing should read `tiles()`; do not call `result()` per `step`.
- **Very small contour interval:** output is unbounded, and a triangle spanning 100000 or more levels silently gets no contours. A refusal needs a product decision on the limit.
- **Collinear pad sides at survey coordinates:** `Linear::vanishes` uses absolute tolerances, so batter strips of two collinear sides may not be recognised as equal and leave noise slivers. Measuring pads in a local frame would remove it.
- **Framework:** the `in_circle2d` filter should be fixed at its source (permanent bound); other callers are affected.

## Registry

Item 16 anchors exist (`TerrainModel`, `infer`, `READS`, `edit`, `set_pad`, `step`, `progress`, `surface`, `SolidFamily::Terrain`). Rows 1 and 2 are applied; the lock entry and consumers are missing. The row was updated.

## Later change
On the coordinator's order the crate now calls the framework `in_circle2d` (made exact in live by bim-live, uncompiled); `tin`'s own filter and integer fallback and the `semio-framework-number` dependency are removed. The `circles` fixture still tests `circle_side`.
