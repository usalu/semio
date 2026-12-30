# Isolated dots in smooth surfaces (terrain drawing)

## Cause
- The drawing of the 750 x 750 terrain has mesh edges shorter than a pixel. Near tangent to the view a few of them fold into a silhouette knot of 1 to 3 edges, connected to nothing.
- Probe (`site-dots-probe.ts 750 256`, `site-dots-why.ts`): 5 to 9 such visible-line knots per view, bounding boxes 0.19 to 0.78 px; no hidden pieces beside them.
- Line cleanup only dropped connected components with a path length below 0.25 px. A zigzag knot is 1 to 2 px long and passed; with round caps it prints as a dot.
- Not the cause: hidden-line gaps and joining tolerance.

## Fix
- `Cleanup` drops a connected component whose bounding box diagonal is below `minimumExtent` (`minimum_extent` in Rust), replacing `minimumLength`.
- Threshold: the thinnest drawn line (styles and layer widths), at most one CSS pixel of the sheet (`dpi / 96`). Before: 0.25 px.
- Kept by construction: hatch (not part of the cleanup), dash gaps (stroke-dasharray), anything connected over a larger span.
- Side effect: an authored model line or a solid that spans less than the threshold and touches nothing is left out.

## Checks
- `🖼️IconRenderHost/🧪️tests/🫧️fragments` (librsvg raster as the independent check): fails before (2 dots), passes after.
- `🧹️cleanup` fixture: three new cases, compared with polygon-clipping.
- Bun: clean-drawing 44, section-drawing 11, line-visibility 43, line-cleanup 8, drawing 2, fragments 2; `repo test-file` svg-export 5, fragments 2.
- `repo test-file` of the line-cleanup test did not run: prerequisite `@semio-tech/ui-styling-tokens:generate` failed.
- Rust (cleanup, its test, exporter candidates and settings) is changed but not compiled or run.

## Site (`site-dots` build, journeys 3, 4, 5, 15 pass)
- The terrain drawing has no dots.
- Import 20 MB to drawing: 4383 ms before (earlier run, other load), 3519 ms after. Redraws of journey 4: 396 to 843 ms, section 1143 ms. No before run under the same load.
