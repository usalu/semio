# EPS conic paint on radius-corrected arcs

The EPS writers measured conic mesh reach from each arc's authored radii without its start point. An arc from (2, 300) to (62, 300), authored with radii (1, 10), scales to radii (30, 300). The old estimate yielded mesh radius 100, leaving most of the arc unpainted.

Both EPS writers now use the shared subpath-aware ConicPathReach and reset it for each conic pass. The language-neutral EPS fixture requires a mesh radius of at least 300 in both implementations and exercises the TypeScript EPS interpreter against the independent raster scene. Sharp renders the interpreter output.

The complete TypeScript EPS suite passed 24 tests and 470 assertions (run 20261230T165819096Z-69543-uuvg4u). The red test could not start before the fix because the host was waiting for memory recovery. The focused native shared-fixture test, `repo test-rust --json -- semio-s-artifact-draw-drawing-io::eps_write_matches_the_shared_fixture`, timed out and was cancelled (exit 130) in run 20261230T165820230Z-69911-al0b72. Fleet blocker g1-m10-1098 records the capacity delay.
