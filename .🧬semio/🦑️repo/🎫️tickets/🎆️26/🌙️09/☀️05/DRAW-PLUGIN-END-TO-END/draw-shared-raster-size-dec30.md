# Draw raster size across paint, effects, and preview quality

Draw now shares the dimensions used to paint an asset-backed image with viewport fit, effect bounds, and raster quality decisions. If an asset omits one dimension, effect bounds use the same fallback as painting. The bounds also use the painter's defaults for omitted affine entries.

For other image records the quality calculation now uses the painted rectangle, including dimensions stored on its base record. It uses the two projected screen edges, zoom magnitude, device pixel ratio, and the proper preview or original crop. Image rotation preserves the edge lengths, while a structured image's affine transform can change them.

The effect-bounds regression returned an unbounded result before the change in `20261230T162112011Z-60660-mognnz`. The original-demand regression used 64 pixels for an image painted at 1200 pixels before the change in `20261230T162112006Z-60659-1juaaf`. The neutral fixtures also cover a small rotated record and the established signed and omitted dimensions. Sharp independently verifies the preview dimensions used by the demand test.

The Canvas2d suite passed 70 tests and 380 assertions in `20261230T162205325Z-75887-hzg4u8`. All 17 mounted startup, image retention, and layer-boundary tests passed in `20261230T162205325Z-75889-z33pg3`. The most recent production job observations still show memory admission waits. The local Pages manifest remains a preview.
