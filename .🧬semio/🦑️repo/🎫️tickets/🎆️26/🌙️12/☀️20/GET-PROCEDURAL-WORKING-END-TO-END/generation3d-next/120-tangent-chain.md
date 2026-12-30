# 120: tangent-chain selection for fillet and chamfer

Found in the live tree and the stack: nothing (no chain operator, engine method or catalogue entry); blends refused partial arcs and two-of-three corners.

Done: opt-in `tangentChain` (default false, EN/DE label) on `brep.solid.filletEdges`/`chamferEdges`, direct and retained-kernel paths; `tangent_chain` + `BlendJob::chained`; partial plane/cylinder arc blends (torus, cone); tangent joint (shared cross-section); notice `blend.tangent-chain` (added, edges). The direct two operators now also carry blend notices. Law: engine `⚖️tangent-chain` (Rust, Manifold oracle).

Nothing compiled or run (rustfmt parses). Oracle values were computed with node and agree with Pappus; `🟦️.test.ts` itself has not run.

Reviewer, check:
1. `cap_patch`: sweep sign for fillet (axis = plane normal) vs chamfer (into solid), swapped `end_vertex`, p-curves and face winding on partial torus/cone (`validate_sync` in the law).
2. `tangent_joint`: station of line vs circle tangency; `blended_face_of` with two faces; welded shared end edge; closed 8-edge ring.
3. A certified box path ignores the flag (a box has no tangent edges).
4. Compile: new `tangent_chain` field on two `BrepOperation` variants (both registries, generation3d brep-feature, engine test).

Unsupported: chains through concave arcs, arcs on non-perpendicular or non-cylinder faces, a chain ending on an arc at a kink, NURBS/ellipse edges, arc radius <= fillet radius (not clamped), holes beside an arc blend (refused), asymmetric chamfer and variable fillet, generation3d's own fillet/chamfer widgets (flag off).

Follow-up: regenerate the brep `🧩️component` descriptor.
