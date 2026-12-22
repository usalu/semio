# Mesh projection review

The SVG path clips triangles and segments in homogeneous coordinates, projects them to screen and NDC depth, intersects each projected segment with triangle barycentric half-planes, and unions hidden parameter intervals. This interpolation is valid for both orthographic and perspective NDC depth.

The fixed depth tolerance of four f32 epsilons in NDC cannot distinguish some separated surfaces at large perspective distances. Removing it outright introduces coplanar self-occlusion from float error; a robust repair needs higher-precision projection and a coplanarity policy. The GLB outline accumulator generates view-independent one-degree crease edges rather than view-dependent smooth silhouettes. Its 1.001 local scaling also displaces projected edges from source surfaces; projected geometry should use unscaled edges separate from any realtime outline.

BRep source topology is not available in the GLB-only export route. The existing BRep snapshot also lacks complete geometric information for arbitrary trimmed curves.

## Precision changes

Native SVG classification now retains f64 for clip-coordinate arithmetic, perspective division, triangle and segment intersection, and the spatial index. Input positions and the camera matrix remain f32, so this is not full double-precision world geometry. Both classifiers use a 64-ULP f64 depth threshold. The shared fixture includes a 2e-7 NDC separation, checked by the existing independent Three raycaster test. Line-only meshes are admitted by the native SVG exporter. Focused native and browser tests were queued by repository capacity and had not returned at the time of this note. Smooth silhouettes remain outstanding.

## Silhouettes and verification

Both native and browser exporters now add view-facing smooth edges through directed, quantized edge pairing, preserving the existing one-degree crease threshold. A zero-facing incident is treated as a silhouette against a nonzero facing. Pairing is bounded and native cleanup is incremental. This follows the current mesh crease topology, including its limitations for nonmanifold edges; it does not reconstruct analytic BRep curves. The browser test suite passes 13 tests and 7,240 assertions, including the shared 2e-7 depth fixture, Three raycaster and Three EdgesGeometry comparisons, and an SVG silhouette integration case. Native test requests remained queued; one test-file call timed out after 300 seconds.

The native exporter now has a discriminating integration regression that supplies no precomputed edges and expects the smooth silhouette. Its SVG test fixture helper accepts an optional explicit edge list. This native regression remains unexecuted pending repository capacity.

A distant perspective fixture additionally projects a face at z=-1000 and a line at z=-1001; Three raycasting independently confirms occlusion. Browser verification now passes 14 tests and 7,242 assertions. The native counterpart remains queued.

After shared BRep integration, the browser suite passes 15 tests and 7,246 assertions. The focused native `repo test-rust` request also timed out at 300 seconds; native compilation and the added native projection and SVG tests remain unverified.

## Exact and nonmanifold topology

Silhouette pairing now uses exact source coordinates (normalizing signed zero), compares all incident faces independent of winding, and emits each supplemental edge at most once. Browser boundary and crease extraction also streams from exact source topology; the BRep path retains authored curves as the boundary authority. Face pairing yields every 1024 comparisons in the browser and takes at most 32 comparisons or transitions per native step; cleanup is incremental. Shared fixtures cover small coordinates, inconsistent winding, three incident faces, no opposing faces, and high-valence yielding; Three.js independently checks fixture normals. The browser suite passes 21 tests and 7,263 assertions. A standalone nightly Rust probe importing the production projection modules passes 4 tests including the same fixtures and bounded cursor; the complete native SVG crate remains unbuilt.

An additional SVG integration test confirms the exact topology exports three visible edges from a tiny triangle for which Three EdgesGeometry produces none. Browser verification now passes 22 tests and 7,265 assertions. The repository TypeScript typecheck also timed out in the capacity queue.
