# Paged Raster Structural Vectors

The language-neutral fixture captures a projection of actual RasterNativeDocument fields, with 1-based parent/value identities and 0-based ordinals. It covers a valid group/pixel/adjustment forest and nested intrinsic values, and isolated layer cycle/order, asset duplicate/order, intrinsic cycle/duplicate ownership/order, and parameter duplicate/order cases. The independent Python SQLite oracle passed all ten expected verdicts (run 20261221T043820726Z-82534-670ek1).

This projection is not a complete native wire document or Pack. It references the existing authored content-hash image fixture and digest; the real child must be minted by the production owner. The oracle does not validate image bytes, content hash, scalar variants or paged runtime progress/cancellation. The receiver owner must apply these vectors to actual generated wire rows and separately verify image and round-trip semantics.
