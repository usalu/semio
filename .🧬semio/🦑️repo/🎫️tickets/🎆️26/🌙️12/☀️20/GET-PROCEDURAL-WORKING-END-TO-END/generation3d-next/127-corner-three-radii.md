# 127: three radii R1 > R2 > r at a right box corner

The corrected derivation holds (my 125 note missed section b): a straight blend down to depth R1; a torus piece (major R1−r, minor r) on cylinder 1 and side 2 down to R2; then the canal on both offset cylinders, in closed form `d1 = R1 − cos θ·√(a2(a1+D+a2 sin θ)/(1+sin θ))`, `d2 = R2 − a2 cos θ`, depth `R2 − a2 sin θ` (a = R−r, D = R1−R2). No tracing. Sections join tangentially; the seam vanishes at (R1, R2) on the top face.

Built as a compound corner: two faces, the larger blend's end in two edges, side 2 gains the torus arc. Needs all three faces perpendicular; otherwise 123's spline chain with its tolerance notice stays. Replaces 123's 3/2/1 law row. Torus exact; canal and contact curves are splines refused above 1e-7.

Nothing compiled or run (rustfmt parses). Volume 459.63 from the Node dense mesh.

Reviewer, check: ring orientation of torus and canal; welding of shared edges (torus stored first); splice direction on side 2; p-curves (torus circle onto the spline face); apex pole in validation/tessellation; all 12 box edges at 3/2/1. Laws: engine `⚖️corner-three-radii`, `⚖️corner-radii`, flow `📣️retained-notices` (retained path).
