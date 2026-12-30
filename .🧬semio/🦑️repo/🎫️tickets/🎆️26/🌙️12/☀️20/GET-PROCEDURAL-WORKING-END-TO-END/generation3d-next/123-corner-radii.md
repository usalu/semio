# 123: one radius per edge at shared corners

Why direction decided: not a geometry or topology fault. The only way to ask for different radii was `filletVariable` (start → end radius), and a box builds its edges in rings, so radii arriving at a corner follow build order. `radii` on `brep.solid.filletEdges` (one per edge, EN/DE) does not depend on direction. `filletVariable` corners are unchanged.

Built: `BlendJob::fillet_radii`: largest-radius edges first, then the rest plus the new arcs as one tangent chain. Equal remaining radii: torus (exact). Different: canal surface as rational NURBS (192 sections, checked <= 1e-6 at midpoints, notice `blend.corner-radius-ramp` with the measured value). If it cannot be built: smallest radius, notice `blend.corner-radius-unified`. Corner setback patch: not built.

Nothing compiled or run (rustfmt parses). Volumes: closed form (3/1/1) and Manifold under node agree; TS test files not run under bun.

Reviewer, check:
1. Whether the NURBS faces pass `validate_sync` (p-curves on cylinder and spline face are fitted) and `volume_sync` handles them; the tolerance 1e-6 and ACCEPTED are not measured.
2. 3/1/3: the radius-3 end of the arc is a pole (surface normal degenerates at one point).
3. Progress and recovery when a stage fails mid-job; minted-edge welding between spline end curve and cylinder arc.
4. `radii` skips the certified box path; laws: engine `⚖️corner-radii`, flow `📣️retained-notices` (8 corners, both paths).

Falls back: radii too large for a face or edge, holes near a changing-radius arc. Refused: two-of-three corners. Follow-up: regenerate the brep `🧩️component` descriptor.
