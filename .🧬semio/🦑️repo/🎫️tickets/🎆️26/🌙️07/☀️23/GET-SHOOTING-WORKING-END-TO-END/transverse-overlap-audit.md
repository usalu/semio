# Two overlapping transverse cutters

Current multi-axis and opposed paths require strictly disjoint cutters. `planMultiSphereCuts` rejects a pair whenever their volumes overlap, even when their circular rims on the stock remain separate. `generateInteractingSphereCut` supports one transverse and one strictly enclosed cutter; it rejects a second transverse cutter. Intersecting cutter rims on the stock are a harder case: their cutter-cutter seam ends at triple intersections, and neither the stock rims nor the seam remain whole circles.

The smallest next family is exactly two transverse cutters, each crossing the stock, whose stock removed caps are strictly separated and whose mutual intersection circle lies strictly inside the stock with a Float32 safety margin. Use this neutral fixture:

```json
{"stock":{"center":[0,0,0],"radius":3},"cutters":[{"center":[2,2,0],"radius":2.1},{"center":[2,-2,0],"radius":2.1}]}
```

The cutter center distance is 4, below their combined radius 4.2. Their intersection circle lies in x=2 with radius sqrt(0.41), so it is inside the stock sphere. The stock cap axes are 90 degrees apart and their angular half-widths are about 42.1 degrees, leaving strictly separated stock rims. This is a geometry fixture, not evidence that the present production generator supports it.

The existing interacting-cut routine cannot be invoked unchanged. Its sphere-union intersection circle and consistent shared sampling are reusable, as are its per-cutter two-rim spherical belt/hull approach and Float32 orientation/intersection certificates. Both cutter patches now need a stock rim and the shared cutter-cutter seam, and the stock hull needs two independently certified cap openings. This requires refactoring strict pairwise-disjointness out of the stock-rim planner only after separately certifying cap separation, seam-in-stock clearance, and every patch-patch/patch-stock relationship; retain progress, cancellation and work budgets.

The section arrangement must also handle two transverse disks. Existing `diskDifferenceCrossingUnion` requires the second disk strictly inside stock and returns at most one outer loop. Independent polygon-clipping for the fixture gives two disconnected components at section planes z=0 and z=0.5 and one component at z=1. Tests must compare both area and component/hole topology and verify watertight oriented shared edges in 3D. A simple outer-minus-all-subsequent-holes area assertion is invalid for multiple positive outer loops.

For a harder contrasting fixture, keep stock radius 3 and cutter radii 2.1 but put centers at [2,1.5,0] and [2,-1.5,0]. The stock cap rims intersect, yielding triple vertices and a clipped cutter-cutter seam. Supporting it requires coordinated triple-point welding, arc splitting, and new exact and Float32 certification; it is not an incremental removal of the disjoint-cap guard. All pair tangencies, near-triple points, insufficient margin and exhausted budgets should remain fail-closed.


## Private overlapping-transverse mesh

`generateOverlappingTransverseCut` accepts exactly two overlapping transverse cutters when their stock caps and each cutter’s stock and mutual caps are strictly separated and the complete mutual circle is inside stock. It emits stock-local Float32 positions, stock and per-cutter indices, both stock rims and the mutual rim. Candidate and triangle counts are bounded; exact Float32 supporting-face, lid, seam, global orientation and cutter-patch intersection certificates fail closed. Work is cooperatively yielded with a shared maximum of two million counted operations. The independent language-neutral fixture `(stock radius 3; cutters [2, ±2, 0], radius 2.1)` passes Three.js normal, radial, manifold, intersection and analytical-volume checks at π/8. Triple intersections, tangencies, exhausted work and triangle budgets are refused. A translated fixture checks local coordinates and iterator cancellation. Strict TypeScript passes. The supported slice is private and is not wired to runtime; strict certificates can reject valid inputs when sampling or Float32 separation cannot prove the result.

Measured generator time for the fixture was 263 ms, with 380 vertices, 760 triangles, 639,856 counted checks, 2,578 yields and maximum edge angle 0.5481 radians. Stock and mutual rim centers are stock-local; add the returned origin for world coordinates.

The interacting and transverse cutters now share the exact triangle separating-axis certificate in `float32-hull.ts`, retaining their pair and work bounds. The transverse control flow has been expanded. All 25 interacting, coaxial, transverse and hull tests and strict TypeScript checks pass.
