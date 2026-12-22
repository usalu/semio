# BRep projection assessment

Icon export requests exclusively reserve GLB assets and deliver World3dMeshAsset. IconSvgExport reads mesh.edge for line candidates; the path has no BRep authority. Mesh edges must not be presented as BRep topology.

SemioBrepSnapshot contains topological vertices, edges, loops, coedges and faces and line, circle, ellipse and NURBS curves. Its 3D edge record lacks an explicit trim range, while ellipse stores axis and radii but no major-axis direction. Thus arbitrary trimmed circles/ellipses cannot be reconstructed unambiguously from this record alone. Coedge prange is a p-curve range and is not generally a 3D curve parameter range.

A complete path requires explicit 3D trim parameters and curve frame in the source schema, a topology-preserving acquisition route alongside triangulated face occluders, bounded adaptive tessellation at projection, and shared visibility classification. Unsupported or incomplete topology must return an explicit failure. Curve sampling must preserve seams as authored and avoid substituting triangle edges. Testing requires fixtures for full circles, major/minor arcs sharing endpoints, rotated ellipses, NURBS, seam reuse and partial occlusion, with a separate kernel as oracle.

A standalone schema and Rust evaluator now exist under IconRenderHost/📐️projection/🧊️brep. They are not integrated into a source asset route or renderer; adaptive subdivision and an independent library oracle remain unimplemented. The rational quarter-circle fixture encodes the exact analytic midpoint.

## Current implementation

The payload schema and TS/Rust evaluators enforce explicit frame/trim, strict IDs, 256 KiB/4096-edge limits, 1024 control-point and degree-16 limits. TS fixture and Three.js oracle tests pass. Rust repository test and TypeScript typecheck were submitted but are still pending.

The current incremental sampler uses quarter/midpoint projected chord tests and cannot provide a conservative bound or detect all between-sample eye-plane crossings. Its line fast path returns exact world endpoints for caller clipping. Curved sampling must not be used where a certified bound is required: split NURBS into rational Bézier spans via knot insertion, ellipse into rational quadratic arcs, transform homogeneous controls, bound clip-plane signs and projected convex hull, and subdivide until safe or explicitly fault on budget.

## Conservative kernel revision

Both samplers now prepare rational Bézier arcs and NURBS knot spans incrementally, apply a homogeneous transform, reject hulls wholly outside the six -w..w frustum planes, subdivide uncertain plane crossings, and bound projected hull distance from the finite chord. Budget or floating-point exhaustion returns a fault. Straight lines are emitted exactly to the caller's clipper. Plane crossings may end in an explicit fault rather than a partial result.

The TS tests compare curves to Three.js and check 1001 points on a projected circle against the requested 0.1-pixel tolerance: 9 tests and 1050 assertions pass. A local worst-case 1024-control, degree-16 TS decomposition took 630 ms total, with max generator step 1.37 ms in one run. Rust test-file and TS typecheck calls timed out at 300 seconds; native implementation remains unverified.
