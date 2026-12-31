# Shared path bounds

Added the shared affine path bounds owner required by Canvas2dHost. It computes stationary Bézier and SVG elliptical arc extrema, including degenerate arcs and subpaths. Focused fixtures compare Q, C and transformed arc bounds against 20,001 independently sampled points, including rotated large arcs and both sweep directions. Direct execution passed these numerical checks.

`repo test-file` passed all four tests (24 assertions); the source received an extreme-radii overflow correction after its captured snapshot.
