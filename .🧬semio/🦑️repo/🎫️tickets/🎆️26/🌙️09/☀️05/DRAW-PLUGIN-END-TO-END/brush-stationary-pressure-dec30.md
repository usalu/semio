# Stationary brush pressure

Canvas down and move forward pen pressure to the real DrawingSession paint lane. BrushStroke constructs a filled outline from variable-radius nodes, so a stationary dab is the union of its deposited discs. Previously `push` discarded a pressure sample when its position did not move, leaving the first radius even after harder pressure; e.g. size 10 at pressures 0.2, 0.8, 0.1 remained radius 1.6 instead of 4.15.

The neutral geometry fixture now specifies that envelope, and a real DrawingSession regression checks the committed dab width for the same pressure sequence. The small runtime change raises the existing node only for finite pen pressure at precisely its coordinates, never shrinking it; moving and non-pen pressure sampling remain on their prior path. An independent sharp SVG rasterization of the union passed in light run 20261230T033338767Z-26674-5pmb7x, confirming the fixture expectation, not the Rust implementation.

Native tests have not run: the capacity status before this change reported negative 1460 MiB headroom, danger warden and 15 waiting requests. The Rust session and geometry tests therefore remain unverified, and no browser or hardware was exercised. The source-level previous branch is the red evidence, not an observed native test failure. Subpixel movement pressure is deliberately outside this narrowly scoped correction.

## Short moving strokes

A pen move shorter than the per-node spacing similarly lost its pressure: `push` omitted the node and `end` used the last accepted radius. The brush now retains one pending finite-pen radius, computed with the existing smoothing factor, and uses it only when a distinct release endpoint is appended. Accepted moving nodes and mouse input follow their existing behavior. The neutral fixture includes unsmoothed and smoothed short strokes, and a DrawingSession regression exercises a 0.1-world-unit movement below its 0.25-unit spacing.

Independent sharp raster and fixture calculations passed 2/2 in 20261230T033708011Z-60225-dhz0re. They check expected geometry rather than executing Rust. `repo tools exec --light rustfmt` attempted source parsing but waited for the Cargo admission gate; the request was canceled (20261230T033526175Z-94825-aqbpdu). No Rust parse, compilation, native red or green is claimed.
