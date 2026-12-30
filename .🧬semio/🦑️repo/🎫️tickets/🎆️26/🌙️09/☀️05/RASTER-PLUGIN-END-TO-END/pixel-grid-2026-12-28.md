# Pixel grid: merging inside a shrinking group (2026-12-28)

A merge inside a group that shrinks its layers bakes at the layers' own size. TypeScript measurement (`~/raster-features-style/shrunk.mjs`, group scales 0.5, 0.75, 0.3):

| Case | Before the phase rule | With it |
|---|---|---|
| all layers on one pixel grid | 4 of 6 displaced by one layer pixel (0.3–0.75 document px), colour difference up to 255 | 0 of 6 differ |
| layers half a pixel apart | 6 of 8 differ | 4 of 8 differ: one layer picks its neighbouring pixel |

**Bound:** layers on one grid merge exactly. A layer half a pixel off that grid lands at most half a layer pixel (scale/2 < 0.5 document px) from where it was; where nearest sampling then picks the neighbouring source pixel, the colour difference is that of two neighbouring pixels (up to 255 in noise). No notice to the person is needed. Removing it would need baking at twice the size (four times the memory).

Law: `merging_inside_a_shrinking_group_keeps_full_size_within_half_a_layer_pixel` (merge-layers tests). Not compiled.
