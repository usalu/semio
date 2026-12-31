# PDF and EPS directional shadow rasters

A long horizontal shadow used to expand the filter raster above and below the artwork by the full horizontal offset. The EPS regression emitted a 442 × 200 image for a source and shadow that fit in 422 × 24. PDF.js covered the equivalent case with a nested shadow. The PDF raster now measures exactly 94 × 44 at the original 2× resolution, with the same opaque red shadow sample.

Both writers use four directional reach values, composed for nested effects. The shared raster helper chooses scale and reserves pixel rounding room within the original pixel budget for fractional scales. The object or raster child still owns sampling the effect input halo. EPS keeps candidate members when fractional scale could move rounded bounds across the output edge.

The separate positive and negative nested-offset case and the fractional-scale pixel-budget test passed in 20261230T170948578Z-91929-84dx6w. That PDF and geometry selection passed 21 tests and 1,410,754 assertions. The exact 94 × 44 PDF.js specimen passed in 20261230T171018298Z-5358-io3kpt. The full EPS TypeScript suite passed 27 tests and 541 assertions in 20261230T170904101Z-70125-yzhe2h, including color checks against Sharp. Release-source policy passed both cases in 20261230T170956953Z-95026-u3yx2j. Native regression results remain unavailable.

The pinned native and frontend producers still await local capacity. The current CLI exposes no wait-duration setting for live requests. The Pages manifest continues to identify a preview, with staging and production browser acceptance downstream of the producer receipts.
