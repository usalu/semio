# Cubic-linear patch subdivision: numeric-only certificate

The ticket-only ifc-cubic-subdivision.ts accepts a 4×2×3 nonrational cubic-linear Bézier control net of finite IEEE-754 binary64 values and a positive error tolerance. It returns independently certified parameter-square cells; each cell has four emitted binary64 corners ordered (u0,v0), (u1,v0), (u1,v1), (u0,v1), intended as the triangles 0–1–2 and 0–2–3. The returned bound is a conservative Euclidean parameter-matched surface-to-triangle distance in the input coordinate units. It is not a trim, shell, topology, normal, or solid certificate. The output array is mutable; a future authority must retain each bound with its own immutable corner data.

## Bound and exactness

All input doubles are decoded as exact dyadic rationals. Subdivision is exact dyadic de Casteljau halving. On each cell, let P(i,j) be the local cubic-linear net, i=0…3 and j=0,1; let L(i,j)=((3−i)P(0,j)+i P(3,j))/3. The difference between the cubic-linear surface and its bilinear corner patch has Bernstein control values P(i,j)−L(i,j), so for each coordinate its magnitude is bounded by the maximum magnitude of the two interior residuals across both v columns. Let T=P(0,0)−P(3,0)−P(0,1)+P(3,1). On either parameter triangle the difference from the bilinear patch is a scalar times T, with that scalar bounded by 1/4. The L1 sum of those coordinate-wise residual and twist bounds dominates Euclidean error.

Each exact dyadic corner is converted to binary64; the exact L1 difference between the dyadic corner and that emitted value is calculated from their bit representations. At most the largest of the four corner errors is added, since the triangle interpolation weights are nonnegative and sum to one. The entire bound is held as a dyadic numerator over 12; acceptance compares that value to the exact binary64 tolerance without floating rounding. The reported double is rounded upward and verified again by an exact comparison. These laws certify the parameter-matched piecewise-linear approximation of the mathematical surface defined by the **binary64 inputs**. They do not certify JavaScript’s later raster interpolation or a rounded transform.

Inputs are limited to zero or absolute magnitude in [2^-400,2^400], depth at most 12 and at most 4096 terminal or pending cells. The factory copies the 24 numeric inputs and captures its limits and signal before returning an iterator. The iterator yields progress per examined cell and checks cancellation before and after each yield; completion returns cells only after all cells are accepted, and budget/rounding failures throw without a partial result. Memory and exact-integer work are therefore finitely bounded, but the prototype does not enforce per-document shared resource grants or an actual host scheduler. Adaptive leaves can meet at T-junctions and are not a conforming mesh.

## Tests and independent comparison

- Closed language-neutral vectors and schema cover a plane, bilinear twist and cubic bow. Tests compare emitted triangles and source surface against Three.js CubicBezierCurve3, including exact quarter-twist maximum and tolerance boundary, pre- and post-first-yield input/control mutation, reflection and scale, malformed/nonfinite/out-of-envelope controls, cancellation, maximum depth/cells, a binary64 vertex-rounding floor and accepted rounding error.
- All four authentic cube #122/#138/#154/#170 control nets are admitted through the existing root sampler and compared with independent Three.js NURBSSurface. At tolerance 0.01 input metres each has 64 cells, greatest certified bound 0.0053360367335330665 m and greatest sampled comparison error 0.0039062500000001145 m. Sampling is not the proof. Final combined test 11 tests / 5633 assertions, 20261230T044451192Z-22963-t6fosf.
- Independent Decimal.js 200-digit direct Bernstein evaluation checks 768 sample pairs against emitted binary64 triangles without an epsilon and reports no violation (20261230T044502615Z-23494-vr9sb8). This verifies sampled values, not every parameter or source-decimal provenance.
- The 4096-cell neutral stress case yielded 5461 times, completed in one observed 65.1 ms Bun run, and aborted after 200 iterator steps without returning cells. This is not a browser latency, memory-peak or performance guarantee. Strict TypeScript on the pure numeric file: 0 diagnostics, 20261230T044502623Z-23495-2o1zkx.

## Boundary before actual IFC use

The existing sampler must first admit the original surface, its 4×2 control ownership, knot multiplicities and nonrational single span. The numeric algorithm uses binary64 controls, so the exact decimal-to-binary conversion error of each authored IFC control and all source-token provenance remain to be included before asserting an error relative to exact authored decimals. A future transformed-space tolerance also needs certified affine/unit transformation and numerical rounding. Owner-controlled topology must certify oriented 3D edge curves, face bounds and SameSense, consistent parameterization, shared-edge subdivision and matching vertices, nondegenerate Jacobians and complete manifold/self-intersection checks under existing value/work/cancellation grants. These requirements are independent of this certificate.

The official cube remains refused: its lower four edge curves are authored 2D and lack an authorized general 2D-to-3D lift. No cube solid, mesh admission, ordinary source or registered tests were changed.

## Frozen ticket inputs

| File | SHA-256 |
| --- | --- |
| ifc-cubic-subdivision.ts | 166233b42fcaaf43989d288f6c55d26afd4b56f73204a4e2abf4debe5850445a |
| ifc-cubic-subdivision.test.ts | 0c10ece83b16b6b8e5c410add6fd36a70fb1861164726145cd16d3ed4d68108f |
| ifc-cubic-subdivision-cases.json | 04223778d54e1b41c1ac4fe2dce0cb4c4881b5774b6cec700097dd26010a0e37 |
| ifc-cubic-subdivision-cases.schema.json | 6ceab5ba66bb485c42bcb77f2e6f8ab2e0d73a4584930d4763ec21dc23d94e73 |
| ifc-cubic-subdivision-cube.test.ts | d1a0086b18d0a07cd391c63ad9db0407ed132c8c633552ccc25a1c1386a90a6b |
| ifc-cubic-subdivision-decimal-oracle.ts | 2429f54f73c7bdbdbc010fe9bd2b2999b03933032c6a6951c5e1ec19499c9f2e |
