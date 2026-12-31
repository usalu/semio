# EPS inactive matte coverage

The EPS scope scan ignored matte members that were hidden or had zero opacity. If every matte member was inactive, the scope was emitted without a clip and its content became visible. Red run 20261230T171933001Z-64395-cubxt2 exposed red where the independent scene raster and Sharp-rendered reference showed white.

Both EPS writers now recognize the matte scope independently of member visibility. If no visible outlines remain, they issue an explicit empty PostScript clip; visible members retain the existing hard-clip or raster decision. The shared SVG matte fixture also checks that a hidden member followed by a visible member still paints normally. Scanning remains incremental.

The full TypeScript EPS suite passed 29 tests and 6,694 assertions in 20261230T172029830Z-92121-hyqjai. Its three matte cases compare the interpreted EPS against the scene raster and an independent Sharp SVG. A native test uses the same fixture but has not run due to host capacity.
