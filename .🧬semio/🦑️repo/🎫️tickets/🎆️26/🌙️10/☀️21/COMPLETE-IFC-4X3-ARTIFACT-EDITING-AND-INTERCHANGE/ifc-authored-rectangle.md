# Bounded monotone ruled-rectangle certificate

This ticket-only experiment generalizes the previous pinned neutral open-face proof to a narrow class of explicitly authored nonrational cubic-linear B-spline rectangles. ifc-authored-rectangle.ts returns a source-digest-bound diagnostic certificate, not a mesh, solid, export or application authority. It is not limited to particular entity IDs or fixture dimensions.

## Sufficient geometric condition

For normalized u,v∈[0,1], write the clamped single-span surface as

S(u,v) = (1−v) A(u) + v B(u),

where A and B have four cubic Bézier control points. The caller chooses distinct coordinate axes k and l. The certificate uses exact decimal integers to require:

1. Each corresponding pair of control points has the same k coordinate, so ∂v S[k]=0 everywhere.
2. All six cubic derivative controls 3(P[i+1,j,k]−P[i,j,k]) are strictly positive. By the nonnegative quadratic Bernstein basis, ∂u S[k] is bounded below by their positive minimum.
3. All four transverse separation controls P[i,1,l]−P[i,0,l] are strictly positive. By the nonnegative cubic Bernstein basis, ∂v S[l] is bounded below by their positive minimum.

Then S[k] is independent of v and strictly increasing in u, so equal image points must have equal u. With u fixed, S[l] is strictly increasing in v, so equal image points must also have equal v. The surface is injective. Its (k,l) Jacobian minor is ∂u S[k] × ∂v S[l] − ∂v S[k] × ∂u S[l], which is strictly positive and bounded below by the product of those two minima. Thus the surface is regular on the whole closed rectangle in exact source-coordinate real arithmetic. This is a sufficient condition, not a characterization of all regular surfaces. In particular, a valid tilted surface with nonzero ∂v S[k], a decreasing choice of axis, or any interval-based case whose control signs are inconclusive is deliberately refused.

The certificate also requires a single outer bound and four connected, distinct oriented edges and vertex identities in a closed loop; matching point coordinates cannot stand in for shared IfcVertexPoint identity. It checks loop orientation against the bound and surface senses, both clamped 3D cubic edge-to-surface associations using the earlier identity-based owner, and both actual two-point transverse polyline boundaries against surface row and endpoint point identities. It rejects unsupported or ambiguous topology and source forms. These checks do not prove external IFC schema conformance, openings, adjacent-face incidence, a closed shell, global source placement or unit semantics.

## Source and work boundary

Input is an immutable source string limited to 65,536 UTF-8 bytes; the IFC parser has a 4,096-entity limit and receives cancellation. Certificate work is bounded and returns the SHA-256 of those exact source bytes, face and surface identities, axes, source knot domains, edge/vertex identities and exact rational lower bounds. The caller must bind the result to that exact source and its own revision/currentness fence. No UI, mutable mesh or release code uses this ticket experiment.

Because the normal parser exposes real numbers as binary floating values, the proof reads a deliberately narrow unambiguous original decimal lexical subset for point coordinates. It requires one DATA section, no STEP comments or multiline string/binary literals, and standalone one-line Cartesian-point declarations. It accepts signed decimal integers or decimals with at most 32 integer digits and 16 fractional digits; exponent notation and other valid but unsupported encodings are refused. Each used point must also be an actual parsed 3D Cartesian point with finite coordinates. This lexical restriction is essential: a regression showed a declaration hidden in a comment could otherwise forge the exact control values. Two progress checkpoints and cancellation checks bracket graph analysis; no partial certificate is returned.

## Fixtures and evidence

The neutral source ifc-authored-cubic-edge.ifc has face #72 and surface #73; the new separately authored ifc-authored-rectangle-second.ifc has face #172, surface #173 and different dimensions and IDs. Neither is a closed-shell or whole-building model. Their source SHA-256 values are de38731ccf9c32e58e7ce3286a9743966b2ed199462129d7e7627c26da72cc19 and 3e6e4055f2fa75fbb2a61cbbf7cd57060a3110927625ac63700f4caa58e39f28 respectively. Along k=z and l=y, exact minimum normalized-u derivative and v separation are (9/10,1) and (9/5,3), giving positive minor lower bounds 9/10 and 27/5 in their respective source coordinates. These are not world-space, scaled-unit or floating-evaluation bounds.

- Schema/Ajv, original source hashes, both witnesses and independent Three.js NURBSSurface grid observations passed. Folded derivative controls, zero transverse separation, cross-coupled k coordinates, inconsistent orientation, split vertex identities, spoofed commented point declarations, cancellation, oversized input and original cube/basin all refuse. Run 20261231T183438787Z-26789-q0sp57: 3 tests / 415 assertions.
- The split-vertex adversary initially exposed a point-identity/vertex-identity false acceptance in 20261231T183121952Z-78463-x0nc45. Explicit edge-end vertex identity continuity fixed it. The comment-spoof adversary separately exposed the source-token association problem in 20261231T183237764Z-96518-jg9hxn; the conservative lexical restrictions fixed it.
- WebIFC 0.0.81 independently parsed both actual neutral face/surface/curve chains and their shared control references in 20261231T183057992Z-73863-ure5fp. This is not a full external EXPRESS validation.
- ifc-authored-rectangle-oracle.py independently extracts the fixture controls and uses Python Fraction for exact derivative/separation minima and rational grid corroboration: 20261231T183414126Z-20583-hnvmw2. Finite samples corroborate but do not replace the Bernstein proof.
- Isolated strict TypeScript passed 20261231T183438788Z-26790-di1xal.

This establishes a general mathematical certificate for the declared narrow form and two neutral examples. It does not interpret the original cube's bare lower 2D curves, accept its edge/surface discrepancy, prove the basin's periodic curves, or admit any shell. No ordinary source, UI, registered test, release or frozen registry changed.
