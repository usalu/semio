# Surface polygon hole index

The active tiled-map model index omitted `OverlayEntry.holes` and dropped the authored `MapOverlayFeature.holes`. The sibling index already projects each ring with the exterior projection. The active index now follows that implementation; bounds remain based on the outer ring. Both host picking paths consume the projected rings.

The existing neutral overlay-picking fixture includes an empty hit inside the hole, hits at both sides of its boundary, and crossing rectangle/lasso cases. `surface-hole-index-test.rs` is a focused standalone Rust test of the actual index with two hole rings and independently calculated projected coordinates. Its compilation was requested as receipt `20261228T114942125Z-55490-oo5jr2` but remained in managed capacity admission and was cancelled to avoid holding up active releases; it has not passed or failed. No full build was started.
