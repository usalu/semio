# Walls After First Basement East

Both historical House IFC captures agree on the following rows. IDs are historical acceptance evidence, not runtime constants.

- East North: #625–636, outline [585,625,626,591,585], axis [605,498], wall #635, material #636. Both reused outline points and axis #605 come from Bay; #498 predates it.
- North: #637–648, outline [625,637,638,626,625], axis [498,524], wall #647, material #648.
- South: #649–660, outline [649,613,614,650,649], axis [468,497], wall #659, material #660. Reused outline points are from first East, not its immediate North predecessor.
- Spine: #661–676, four new outline and two new axis points, wall #675, material #676 with layer set #258 and offset .125 rather than #265 and .185.

In the staged writer, basement-contour lines 18 and 52 hardcode wall 5, and swept-body lines 96–98 bind Bay material and wall 5. Their progression can be generalized through a typed predecessor material plus issued wall identity and source-bound per-point writer receipts/point-once lookup. Point custody must span nonadjacent walls; Spine also needs the non-reused axis path and its own material identity. No build was run.
