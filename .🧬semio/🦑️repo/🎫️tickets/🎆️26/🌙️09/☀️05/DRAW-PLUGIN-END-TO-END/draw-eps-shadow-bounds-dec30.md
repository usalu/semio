# EPS directional shadow bounds

A blue 10 × 10 rectangle with a 200-unit horizontal red shadow was rasterised at 442 × 200 pixels because the old uniform filter reach expanded both axes. The language-neutral fixture requires 422 × 24 pixels and checks source and shadow against an independent Sharp-rendered SVG. Before the change, run 20261230T170549258Z-78374-2gz1hn failed the image-dimension assertion.

The EPS writers now apply shared directional effect insets to each member's geometric extent and use the shared bounded pixel extent for planning, merge decisions and final image placement. The maximum nested effect count controls the output-pixel rounding guard. At less than full scale all members are retained to avoid incorrect culling at fractional pixel boundaries. The raster child retains responsibility for sampling the effect input halo.

The full TypeScript EPS suite passed 27 tests and 541 assertions in run 20261230T170904101Z-70125-yzhe2h. The focused case also passed in 20261230T170722284Z-20666-k0th0e. The native shared-fixture run 20261230T165820230Z-69911-al0b72 timed out and was cancelled (exit 130) while waiting for host capacity; no native pass is claimed.
