# Original cube: four common side rails and lower-plane hypothesis

This diagnostic remains **wire-only** and operates only on the exact source SHA-256 `c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161`. It adds no product implementation or face admission. The case is language-neutral `ifc-cube-shared-rails.json`, checked against `ifc-cube-shared-rails.schema.json`. The test uses Decimal.js as an independent arithmetic implementation.

All four shared side-patch boundary curves have equal control coordinates, in the same increasing cubic parameter direction, even though their point identities differ. With both surfaces having the same clamped cubic U knots and degree-one V, equal controls imply equality of these complete mathematical boundary curves, not just of samples:

| Edge | Adjacent surfaces | First controls | Second controls | E | F |
| --- | --- | --- | --- | --- | --- |
| #93 | #122, #170 | #123 #125 #127 #129 | #172 #174 #176 #178 | (0,-10,-10) | (0,-2,10) |
| #81 | #122, #138 | #124 #126 #128 #130 | #139 #141 #143 #145 | (10,0,-10) | (2,0,10) |
| #85 | #138, #154 | #140 #142 #144 #146 | #155 #157 #159 #161 | (0,10,-10) | (0,2,10) |
| #89 | #154, #170 | #156 #158 #160 #162 | #171 #173 #175 #177 | (-10,0,-10) | (-2,0,10) |

Coordinates are integral in units of 10^-16 metres. E and F use the Bernstein residual identity in `ifc-cube-rail-bound.md`. Each nonzero coordinate is bounded by 10/(4×10^16) = 2.5×10^-16 metres under matching affine parameters; the remaining coordinate is exactly zero. Nonzero E and F show that each shared side-patch boundary fails exact equality with its authored straight polyline even though the two adjacent patches coincide with each other. This is a coordinate-wise real-arithmetic bound, not a floating-point bound, authorized tolerance, or certification of the full shell. Edge/patch correspondence relies on the pinned source and the previously recorded topology; this diagnostic does not independently parse every topology relationship.

For the lower plane #100, placement #101 has origin (-0.5,-0.5,0), x direction (1,0,0), and normal (0,0,-1); therefore its orthonormal y direction is (0,-1,0). If a lower 2D coordinate (u,v) were interpreted directly as that plane's surface parameters, the resulting point would be (-0.5+u,-0.5-v,0). Exact comparison against all eight associated vertex occurrences shows that this candidate misses every one, by -0.5 in x alone. A direct world-XY z=0 lift matches all eight vertex occurrences. This comparison rules out the specific direct-cap-parameter hypothesis for these edges; it does not prove or authorize world-XY embedding and does not address other possible mappings.

Managed light run `20261231T161447107Z-3069-hluugw` passed one test and 1,016 assertions. Ajv validated the neutral case; Decimal.js independently checked matching patch evaluations and the bounded line discrepancy at 41 parameter values per rail and coordinate. Exact equality and the all-parameter bound follow from the Bernstein control and residual identities, not from sampling. The gate rejects altered source and cancellation. The test does not claim an independent IFC topology validation, full trim certification, face orientation or shell manifoldness; see `ifc-cube-advanced-brep-dimension-authority.md` for the unresolved semantic authority.
