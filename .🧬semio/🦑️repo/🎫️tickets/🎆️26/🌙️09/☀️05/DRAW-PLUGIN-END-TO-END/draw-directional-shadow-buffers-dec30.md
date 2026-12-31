# Draw directional shadow buffers

The cached compositor now pads each side of a shadow according to its offset and blur. It uses the opposite side of that padding when deciding which source pixels outside the viewport can affect the view. Nested group bounds accumulate each descendant's directional padding so a shadow still reaches into view from either side.

A neutral fixture draws a ten-pixel rectangle with a shadow offset 60 pixels horizontally. The independent Canvas reference verifies the shadow pixel. The previous renderer allocated a 132 × 132 bitmap for this fixture in `20261230T162621927Z-50281-f1sccz`. The current renderer allocates 71 × 12 with the same reference pixel. The adjacent nested cases still render shadows cast from either side and with combined offsets.

The Canvas2d suite passed 75 tests and 390 assertions in `20261230T162708446Z-63820-55g9th`. All 11 viewport effect tests passed in `20261230T162708407Z-63819-ko0qgj`, including panning, zoom settling, CPU refinement, surface budgets, and nested effect retirement. The updated production source policy requires the effect cache source, and its two tests passed in `20261230T162726518Z-69069-pjtrsb`.

The production producers, browser acceptance, and Pages promotion remain queued. The local Pages manifest still identifies the existing preview.
