# Grid2D raster sibling audit

The held `be2b82af4697` Grid2D mounted raster has a `surface: BuiltNode` parameter together with a function-local `use semio_ui_contract::*`, and its two uses resolve against the imported `surface` function. The live owner was concurrently repaired by the assigned writer by renaming the parameter and both uses to `built_surface`. The held SHA-256 is `fc6946f35cbbd4b49baa7fb31284aed2edaa41cb7d20b63e06aed56e6f7a72a5` and live SHA-256 is `e71f1d08c2d6d7400ace96676b024d8c1684a94b80e151c9fc73a4f5905bf736` (`20261228T183659724Z-52220-z2z34s`).

A bounded scan of 18 non-test WFC raster/preview Rust files against this cut found all present and only the mounted raster changed; no other scanned live file combines `use semio_ui_contract::*` with a `surface` identifier (`20261228T183652543Z-51781-620z8m`). This narrow source search does not establish compile or runtime success. No source was changed or compiled by the auditor.
