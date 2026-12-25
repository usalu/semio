# Shared exact predicates: weak copies removed (patch only)

Patch: `predicates-shared-1223.patch` (24 files, includes the g1-m15-424 fix below, `git apply --check` passes). No live file edited. Nothing compiled, no cargo.

## Tie rule (one, for every user)
`in_circle2d_tied` (Rust `⚖️predicates/🦀️.rs`, TS `inCircle2dTied` in the new `⚖️predicates/🟦️.ts`): exact sign; on a cocircular point, a symbolic lift in `(x, y)` order. It depends on coordinates only. The diagonal of four cocircular points never ends at the lexicographically greatest of them. A point equal to a corner is not inside. It is the rule terrain's `tin::in_circle` already uses, plus that last guard.

## Users
| User | Change |
| --- | --- |
| Framework tessellation | `in_circumcircle`, `ensure_ccw`, cavity containment, locate walk, convex-quad and segment-crossing tests are exact; a repeated point is skipped explicitly. |
| Norm section mesh | `in_circle` and its `1e-12·scale⁴` tolerance removed; flips use the tie rule; crossing, containment and ear convexity are exact. |
| FEM triangulation | `🎯️predicates` keeps only `[f64; 2]` adapters (results are now -1/0/1, not determinants); Bowyer–Watson and constrained refinement flips use the tie rule; `ccw_triangle` (`<= EPSILON`) and `segments_cross` (`64·EPSILON`) are exact. |
| Print `📍spatial` | Uses the TS twin: tie rule, exact hull turns, exact circumcentre collinearity. The seed triangle was clockwise and is now counterclockwise. Triangles are counterclockwise and start at their smallest index (their start vertex changes). |

## What may change
- Diagonals of cocircular quads (grids, rectangular faces, regular rings). Triangle counts stay.
- Near-cocircular and near-collinear inputs now get the true sign, so slivers formerly dropped or kept by a tolerance can differ.
- Not fully order-independent: tessellation constraint recovery depends on ring edge order where it has to flip; norm Rivara refinement and FEM Ruppert insertion break equal-length or insertion ties by index. The Delaunay and flip results themselves are order-independent.
- FEM `cavity_encroachments` keeps the strict `incircle > 0`: it only collects encroached edges and chooses no diagonal.

## Fixtures and tests
- No existing fixture was found that depends on a wrong sign. Searched: tessellation, FEM mesh, norm section and print chart fixtures (the print `delaunay` rows have 3 points). Not verified: mesh digests elsewhere and the FEM mounted footprint and allocation fixtures; a failure there is to be decided by the exact-rational oracle.
- `⚖️predicates/🧪️tests/🐍️.py` regenerated the shared fixture: `tied` on every in-circle case and a new `cocircular` list (brute force with infinitesimal lifts, rationals, independent of the code).
- New tests read that fixture: predicates (Rust, TS), tessellation, norm, FEM.
- Run here: `🐍️.py --check` passes; the TS predicates and patched `vizDelaunay` matched the fixture under all rotations and reversals with Node on scratch copies; on the demo points old and new give the same triangle set. Not run: Rust tests, the `bun:test` file (no bun on PATH), the print probes.
- Possibly needed: registration of the new TS test with the runner.

## g1-m15-424: norm section far from the origin
`clean`, the area check and the bridge contact used tolerances scaled by the largest absolute coordinate, and area, centroid, second and plastic moduli were summed in input coordinates.
- `mesh::normalise` now returns `Outline { origin, rings }`: the section is moved to the lower corner of its outer ring; `generate`, `geometry`, plastic moduli and the FEM solve work in that frame, and `analyse_section_with` adds the origin back to the centroid and shear centre.
- Tolerance is `1e-8 × extent` of the section (was `1e-12 × |coordinate|`); collinearity is the distance of the vertex from its neighbours' chord. 1e-8 also absorbs input rounding at survey coordinates.
- Law: `🧪️tests/🧫️fixtures/🔲️translation/🔣️.json` (rectangle, rectangle with redundant vertices, chamfered rectangle, T, circle segment at offsets 0, 1000 and 2,600,000 / 1,200,000), read by a new test in `🧪️tests/🔲️section/🦀️.rs`. Oracle `🔮️oracles/🔲️translation/🐍️.py` (closed formulas and exact rational integration; Shapely is not installed here).
- Identity is bit for bit only where the translation is exact (the fixture coordinates are dyadic). Decimal coordinates are rounded by the input itself at large offsets, so cocircular diagonals may then differ.
- Run here: the oracle and its `--check`; a Python re-enactment of the old and new `clean` (old leaves 3 vertices of every section at 2,600,000; new keeps all). Not run: the Rust test.

Thin-walled solver: already size-based and local, unchanged.

## Dependencies
Added in the patch: `semio-framework-3d-brep-vector` to `semio-s-fem-mesh` (and `✏️s/Cargo.toml`), and to `semio-s-plugin-norm-mechanics` (and norm `Cargo.toml`); `serde_json` as a dev-dependency of norm mechanics.

Lock entries (not in the patch; refresh with `repo dependencies lock`):
- `semio-s-fem-mesh` gains `semio-framework-3d-brep-vector`: `✏️s`, `🌎️hub`, FEM bridge, FEM 2d and 3d artifact locks. The FEM bridge lock also needs new packages `semio-framework-3d-brep-vector` and `semio-framework-3d-brep-polynomial`.
- `semio-s-plugin-norm-mechanics` gains `semio-framework-3d-brep-vector` (and `serde_json` in the norm lock): `✏️s`, `🌎️hub`, `✏️s/🧑‍💻dev/🧹️fixture-sweep`, norm, norm bridge and the norm artifact locks. The norm, norm bridge and norm artifact locks also need new packages `…-brep-vector` and `…-brep-polynomial` (check `number`, `value`, `value-derive`; the norm lock has them).

## Terrain in `~/.frz/features1223` (read only)
No circle test of its own: `⛰️terrain/🔺️tin` `circle_side` already calls the shared exact `in_circle2d`. To switch the tie rule, make `tin::in_circle` return `in_circle2d_tied(point(a), point(b), point(c), point(p))` and delete its perturbation body. `circle_side`, `turn` and the ghost-triangle rule stay.

## Weak copies not changed
| Where | Reason |
| --- | --- |
| Tessellation `sees` (`1e-12·len²`) | Deliberate margin that refuses sliver-making Steiner points. |
| Tessellation and FEM `point_in_polygon` | Float ray cast on centroids, not an in-circle or orientation decision on input vertices. |
| Norm `clean`, `touches`, `normalise` area, `is_ear` `min_sin` | Geometric tolerances (dedupe, contact, quality), not sign tests; now scaled by the section's size. |
| 2D `🧱️regions` (`max(1e-8, |coordinate| × 32 ε)`) and `🔀️booleans` (refuses an epsilon below `|coordinate| × 16 ε`) | Tolerance grows with position (1e-8 → 1.85e-8 at 2.6e6, about 7e-3 at 1e12) and the 1e-8 floor depends on the unit. Fix: run the retained job in the operands' own origin and shift the result back, in Rust, TS and their fixtures and benchmark; not done here. |
| FEM `PREPARED_POINT_MERGE_RATIO`, `constrained_segments` `1e-9` | Point merging and segment counting. |
| `📐️geometry/🔺️triangulation` | Ear clip with a documented distance tolerance that defines its collinearity contract. |
| `🏗️mesh-engine/🔺️face-triangulation` | 3D planarity tolerance, not a planar predicate. |
| `🥽️mesh/📄️document/🔺️polygon-triangulation` (`1e-14`) | Ear clip on projected `f32` faces: a candidate for the shared `orient2d`. |
| Norm `🎬️structural-scene/…/🔺️triangulate` (`1e-10`, `1e-12`, `1e-18`) | Ear clip for render geometry: candidate. |
| Norm `🧊️viewport3d/🧮️mesh` (`1e-14`) | Ear clip for viewport meshes: candidate. |
| IFC `📐️geometry/🕳️rings` (`128·EPSILON`) | Import validation whose refusals depend on the tolerance: candidate with its own fixtures. |
| Mass properties `ear_clip` | Already uses the shared `orient2d`; its `1e-15` area cut is quadrature noise. |
| UI `📐️tessellate`, wgpu marquee, picking | `f32` hit testing and drawing. |
| LaTeX `semio-viz-spatial.sty` | `l3fp` decimal arithmetic with its own epsilon; no exact path available. It can differ from the TS twin on cocircular points. |
| Print `vizContours` `collinear` (`1e-9`) | Contour hole assignment, not triangulation. |
