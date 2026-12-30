# Certified cone and torus payloads

The new cone recognizer validates the admitted v2 topology, one complete conical side and planar cap, a full circular base and repeated opposite seam, side/cap pcurves, geometric sample agreement, orientation and positive dimensions. It exposes `{ frame, radius, height }`, with frame origin at the apex and positive frame Z toward the base. The decoder marks the shared seam only after recognition; partial or inconsistent inputs do not receive certification. This is a conservative recognizer, not support for arbitrary conical BRep.

The independently owned and tested torus recognizer is connected as `{ frame, major, minor }`, and its two certified same-face seams are marked. V1 direct wires still cannot supply certified cone/torus metadata or preserve asserted seam tags. No drawing or section source was changed in this slice.

The direct cone/periodic suite passed 5 tests in `20261230T080837846Z-80138-z2ihik`: valid and contradictory cone cases, all four seam fixtures and affine sphere/torus bounds against Three.js. The standalone torus test passed 1,237 assertions in `20261230T080815905Z-70188-cxhoe6`. Scoped BRep TypeScript passed `20261230T080828690Z-76159-0dc4zp`. No broad build ran.
