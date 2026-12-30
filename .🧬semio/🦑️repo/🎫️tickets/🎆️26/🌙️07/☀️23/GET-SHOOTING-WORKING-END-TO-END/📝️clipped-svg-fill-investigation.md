# Viewport-clipped SVG fill investigation

The tetrahedron cutter raster showed the intended hole, but its SVG was empty. Captured projected faces and boundaries reproduced the empty result directly in `Regions`. Adding the missing left boundary from approximately `[-80, -57.3228]` to `[-80, -60]` restored the correct stock rectangle and hole. A separate rectangular-hole `Regions` case also passed, excluding a general hole-handling failure.

Two edge-on triangles had positive projected determinants of approximately `3.12e-17` and `1.98e-16` from floating-point cancellation and were wrongly painted. Their assigned paint caused the boundary selection to suppress the left silhouette segment, leaving the arrangement open. The drawing view now treats determinants within a conservative bound on floating-point determinant evaluation as zero. The real viewport-spanning Chromium regression passes with the fix.

The independent view test compares the projected edge-on and narrow nonzero triangles to Three.js cross products, checks that the edge-on face receives no paint, and confirms that the narrow face is preserved. The four host-port test files passed: 17 tests, including polygon-clipping and sharp comparisons. The browser test is maintained by the coordinator.
