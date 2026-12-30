# Section synthetic target crop draft

The exact-0803 fragment `bim-section-crop-fragment-0810.json` SHA-256 is `d016f02d36e3b307de39be7bc2ac5e4d3ad366d72dc52d5ab9c01d15c6ca0b08`. It records the frozen preimages and four source objects in `🗑️generated/sheet-objects`; generation passed run `20261230T081106766Z-88235-l0gcu9`. It is staged only.

A common rectangle constructor intersects both axes with the resolved view crop and discards empty or edge-only intersections before either opening or room enters the pick index and hover/selection highlight. Plane-span clipping reuses the same interval helper. No crop margin is added: the pre-existing picker reach still applies to cut/edge outlines; its proximity query may report a clipped room or opening within reach beyond its edge, while direct body picking outside the shape returns none.

The language-neutral vectors cover absent crop, partial horizontal and vertical overlap, disjoint axes, touching and zero area. AJV and the independently implemented `polygon-clipping` library passed run `20261230T081119278Z-90735-c4gbhw`. Native fixture code exercises the two synthetic target kinds and edge tolerance, but has not been compiled or run; it constructs target shapes through the shared helper and does not execute the full `unlined` inference path. A native integration run remains necessary.
