# 204: coincident and tangent supports in booleans (gap 2.2)

`204-coincident-supports.patch`, on top of stacks B+C+D. Not applied. Nothing Rust was compiled or run; "today" below is read from code.

## Cases

| Case | Today | With 204 |
|---|---|---|
| Whole spheres, any position | works (15b) | unchanged |
| Split sphere halves, caps, earlier result sharing a sphere, seams aligned | handled by 15, never executed | unchanged |
| Same, seams placed differently | refused at stitch (pieces compare seam midpoints) | pieces match by non-seam boundary plus interior point |
| Coaxial equal-radius cylinders, partial overlap, seams aligned | should work (no curve between the sides, caps imprint) | unchanged |
| Same, seams turned | refused at stitch | pieces match as above |
| Plane or parallel cylinder touching a cylinder from outside along a line inside both faces or on a seam | line imprinted, slit or edge used four times: refusal likely | not imprinted: two shells |
| Same line on a real boundary edge of either face | edge reused | unchanged |
| Skew or crossing cylinders touching in one point | marching finds no branch: refused | tangency, nothing imprinted |
| Sphere off a cylinder's axis touching it in one point | refused likewise | tangency, nothing imprinted |
| Those pairs clearly apart | marched, empty | empty at once |
| Plane or sphere touching a sphere or plane in one point | nothing imprinted | unchanged |

## Still refused or unchanged

- Line tangency where the solids overlap beside the line (a bore wall tangent to a box face) or touch from the same side: the old imprint stays. The curvature test `bend_across_ruling` decides; a rod touching a bore wall from within the hole is a plain contact and gives two shells.
- Skew cylinders touching from inside (their curve crosses itself), and tangencies of cones, tori and NURBS off a common axis.
- Two complete spheres with the same centre and radius inside larger operands (no boundary to imprint).
- Coaxial equal cones and tori with turned seams: not matched.
- Identical whole cylinder faces with turned seams and equal height (e.g. union of a rod with a copy of itself turned about its axis): the new matching runs only after the imprint; this case is unverified and not in the fixture.
- Pieces that the two operands cut into different arcs along a shared rim do not match and stay refused.

## Test

Fixture `🔀️boolean/🧪️tests/🧫️fixtures/coincident-supports/🔣️.json`, Rust and TypeScript tests in `🧪️tests/🔬️coincident-supports/`. Volumes, areas and shell counts are analytic.

The manifold-3d loop of the TypeScript test was run with Node from a copy (bun is not installed): all 27 volumes agree. Manifold's areas differ in two rows (137° rods cut, half balls cut: leftover slivers of mismatched facets), so the TypeScript test checks volume only.

Verdicts needed: `semio-framework-3d-brep-boolean` (`coincident_supports`, `boolean_differential_matrix`, `plane_cuts`), `semio-framework-3d-brep-intersect`, the TypeScript test.

## Doubts

- The turned-seam rows rest on the existing closed-rim splitting leaving both operands with the same arcs; not traced to the end.
- `two-half-balls-sharing-a-quarter` also depends on 15 and on two rims meeting on seams; most likely row to fail.
- `rod-touching-a-box-face-*` and the differential row `cylinder-box-tangent-fuse` now imprint nothing; the latter must still pass.
