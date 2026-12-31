# Original AdvancedBrep cube: exact shared cubic surface boundaries

The original cube's four neighboring side-surface pairs have exactly coincident **cubic surface-domain boundaries**. This is a new source-specific boundary witness, not a certified IFC edge trim or a supported solid. The source remains pinned to SHA-256 c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161. The executable ticket owner is ifc-shared-cubic-rails.ts; its language-neutral data and schema are ifc-shared-cubic-rails-cases.json and ifc-shared-cubic-rails.schema.json.

| Associated edge | Side faces | Surfaces | Equal four-control sequences |
| --- | --- | --- | --- |
| #93 | #131, #179 | #122, #170 | #123/#125/#127/#129 = #172/#174/#176/#178 |
| #81 | #131, #147 | #122, #138 | #124/#126/#128/#130 = #139/#141/#143/#145 |
| #85 | #147, #163 | #138, #154 | #140/#142/#144/#146 = #155/#157/#159/#161 |
| #89 | #163, #179 | #154, #170 | #156/#158/#160/#162 = #171/#173/#175/#177 |

Each equality is coordinate-by-coordinate in exact decimal rational arithmetic, not an epsilon comparison. The owner checks each source face, its declared surface, outer-bound and oriented-edge membership, opposite oriented-edge senses, the four control references on the stated surface boundary, the common clamped cubic knot domain, and exact endpoint equality with both the authored polyline and its vertex points. In each pair the surfaces have equal cubic control sequences and identical u knot domains. Restricting the explicitly clamped degree-one v direction to the relevant endpoint therefore produces the same cubic Bézier polynomial on both surfaces for every u in that domain. No curve sampling or tolerance is needed for that polynomial identity.

Each corresponding IFC edge curve is instead an explicitly authored straight IfcPolyline. For every rail, the exact integer cross product of P1−P0 and P3−P0 is nonzero, proving at least one cubic control lies off the line through the endpoints; Bernstein basis independence proves the cubic image is not entirely that straight line. The independently written Python Fraction oracle ifc-shared-cubic-rails-oracle.py evaluates the exact source control polynomial and the corresponding straight segment at normalized u=1/3. Its signed cubic-minus-line vectors in source metres are:

| Edge | Exact deviation at normalized u = 1/3 |
| --- | --- |
| #93 | (0, −11/67500000000000000, −1/13500000000000000) |
| #81 | (11/67500000000000000, 0, −1/13500000000000000) |
| #85 | (0, 11/67500000000000000, −1/13500000000000000) |
| #89 | (−11/67500000000000000, 0, −1/13500000000000000) |

These minute discrepancies are exact for the authored decimal values and this common parameter pairing. They are not a floating-point tolerance, an author-approved sewing rule, or evidence that some other parameter-space path cannot lie on a surface. They show that the named rectangular surface-domain boundaries cannot simply be asserted identical to the authored straight edge curves. They do not determine the face trims, lower 2D embedding, acceptable geometric tolerance, shared-edge incidence, surface orientation or manifoldness.

The owner exposes frozen source control points and a bounded floating-point de Casteljau sampler for the four witnessed surface curves. This is a surface-boundary diagnostic only; it creates no mesh, rendering, topological sewing or measurement authority. Input is bounded to 250,000 UTF-8 bytes, original bytes are pinned, the native parser receives a cancellation signal, and work checks cancellation and yields between rails. Numeric sample outputs are ordinary binary floating values and have no certified floating-error budget; the exact equality and noncollinearity proofs come from source decimal integers and the spline representation.

## Exact deviation enclosures and source context precision

The source has representation #183 in geometric context #15, which declares Precision = 0.00001; project #25 assigns unit set #26 containing the unprefixed metre #17. This is a recorded source-context value. The comparison below does not decide the meaning or applicability of IFC precision to edge consistency and does not authorize snapping or sewing.

Let P0…P3 be one exact cubic control sequence and let L(t)=(1−t)P0+tP3 be the affine traversal of the explicitly authored two-point 3D polyline, for 0≤t≤1. Write E=3P1−2P0−P3 and F=3P2−P0−2P3. Expanding the Bernstein basis gives exactly

C(t)−L(t)=t(1−t)((1−t)E+tF).

For each coordinate, its absolute deviation is at most max(|E|,|F|)/4. All quantities in the implementation use exact source integers at scale 10^16. The four coordinate-wise upper numerators, over the common denominator 40000000000000000, are:

| Edge | X, Y, Z numerators |
| --- | --- |
| #93 | (0, 10, 10) |
| #81 | (10, 0, 10) |
| #85 | (0, 10, 10) |
| #89 | (10, 0, 10) |

Consequently each coordinate lies within its stated signed interval, and the Euclidean separation is conservatively bounded by the rational L1 bound 20/40000000000000000 = 1/2000000000000000 = 5×10⁻¹⁶ m for every t. That bound is 5×10⁻¹¹ times the recorded context Precision of 10⁻⁵ m. It is an upper enclosure, not a claim that the actual maximum attains it. Pairing corresponding t values also yields the same upper bound on the Hausdorff distance between these two real-valued curve images, without proving any topological identity.

The cubic uses the surface's authored u interval [0,1224.74487139159], normalized here to t. The IfcPolyline has its own curve parameterization; the source does not establish a shared native parameter domain or parameter correspondence with that u interval. L(t) is an explicitly chosen affine endpoint-to-endpoint geometric pairing, not an asserted IFC parameter conversion. All of these bounds assume exact real arithmetic on authored source decimals, before floating-point evaluation, transformations or unit-conversion error. The bare lower 2D edges and the rest of each face are not addressed.

## Independent checks

- Schema/Ajv, original source, both parsed surface samplers and independent Three.js CubicBezierCurve3 were checked at 33 normalized parameters on each pair; malformed input limits, digest mismatch, cancellation before and during processing, and out-of-range values refuse. Run 20261231T181610541Z-83820-ny9d3g: 2 tests / 435 assertions, including exact enclosure numerators and precision comparison.
- Independent Python Fraction oracle read the original STEP point declarations directly and verified both control sequences, polyline endpoints and all four exact nonzero rational deviations above: run 20261231T181610511Z-83821-zp1sz0. It also checked the exact coordinate enclosures at 101 rational parameter values per rail; those finite samples corroborate but do not prove the all-parameter algebra. This provides independent arithmetic corroboration; it does not certify IFC trim semantics.
- Isolated strict TypeScript check passed in 20261231T181610515Z-83819-nnj9gz.

The existing top-cap #115 proof and authored-world diagnostic remain separate. The lower bare 2D curves have no established 3D embedding, and no whole-face or shell admission is made. See ifc-cube-advanced-brep-dimension-authority.md and ifc-cube-rail-bound.md. No ordinary application source or registry changed.
