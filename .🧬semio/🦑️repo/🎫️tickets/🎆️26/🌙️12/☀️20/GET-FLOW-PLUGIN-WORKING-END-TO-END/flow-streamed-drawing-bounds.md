# Flow streamed drawing bounds

The shared drawing wire point walk now feeds both the World3d wire mesh and the Canvas2d bounds accumulator. The Canvas2d path no longer allocates the temporary mesh or its edge-position vector. It still applies the existing f32 conversion, finite-point filtering, layer affine transform, sampled Bezier and arc geometry and separately transformed text anchors; World3d retains wire generation.

The new neutral bounds-stream fixture covers an affine line and text anchor, quadratic/cubic/arc/closed geometry, an empty path and malformed transform fallback. The Rust regression compares streamed bounds to the original wire-mesh-plus-anchor result. It remains uncompiled and unrun. Tree-sitter parsing passed run 20261226T200810822Z-67546-176slp. Three.js independently checked the affine and text-anchor expected bounds in run 20261226T200810747Z-67547-svwjfi; this oracle does not establish curve parity or execute the Rust implementation. No Cargo build was started.

## Fixed-stack Bézier samples

The shared wire point walk now evaluates its at-most-four Bézier points in a fixed stack array. The interpolation order, sample count and optional-control filtering are unchanged; it no longer allocates vectors for every sample or interpolation stage. A neutral linear, quadratic and cubic fixture drives a Rust regression comparing all sample positions bit-for-bit with the previous vector algorithm. That regression has not been compiled or run. Three.js independently validated the fixture sample values in run 20261226T200941985Z-78885-gq8xu4; Tree-sitter parsed the changed source and test in run 20261226T200941983Z-78886-cwky2r. The independent oracle does not exercise Rust or prove bit parity.
