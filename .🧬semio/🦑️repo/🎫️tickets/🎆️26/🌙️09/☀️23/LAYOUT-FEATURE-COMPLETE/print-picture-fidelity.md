# Print image resolution across document order

A verified Original could lose print detail when an unrelated tiny image was placed on a later page. The old reducer divided its remaining 4,194,304 samples evenly among the unmeasured placements. In the neutral regression, a 1500 × 2000 Original shown at 360 × 480 pt needs exactly 3,000,000 samples at 300 dpi. A badge on a second page needs 1,024 samples. The previous photo-first order gave the photo 2,097,152 samples and reduced it to 1254 × 1672, or 250.8 effective dpi. Putting the badge first gave the same photo enough room for 300 dpi. Both PDF and PNG shared this policy. SVG embedded the admitted image independently.

The raster planner now totals each non-placeholder image placement's transformed print footprint as it receives its existing layout plan item. It gives each affordable footprint its full allowance. If the total exceeds the cap, each placement gets one sample plus its proportional share of the remaining budget. The per-placement ceilings and the total bound are independent of page order. The reduction also clamps skinny targets when their long axis alone would exceed the allowance. The existing per-source decoder limits, per-turn admission and cancellation gates, and Original integrity/refusal behavior remain in use. Repeated placements receive their own footprint and allowance. SVG keeps its existing content path.

The footprint is an upper bound derived from the placement and output dpi. The planner does not open or decode all Originals to discover small intrinsic source sizes before allocating. A document whose nominal area exceeds the cap can therefore receive a conservative reduction even if some eventual sources use fewer samples. Output still has a separate byte cap. A full-A4 verified 300 dpi image needs 8,703,348 samples and the existing cap is 4,194,304, so it remains a lower-resolution output with the existing loss report. Full-A4 600 dpi PNG has the requested canvas resolution while the independent image budget still caps its embedded source detail. A future increase in print-detail capacity needs bounded raster storage, streaming or compression plus a separately admitted output byte budget.

## Font and shaping audit

PDF, SVG, and PNG consume the live paragraph owner and genuine glyph contours. The normal paragraph export carries the glyph's frame rotation and center through `ExportTextState`, so the older report that text rotation was lost through a chrome-only rectangle lookup does not describe this path. PDF additionally emits invisible Unicode text once at each shaped cluster's first glyph. It embeds the actual bundled semantic face and derives the PDF descriptor metrics and name from those bytes. Visible PDF glyphs remain outline paint, with the authored style recorded separately from the invisible font resource. This design makes searchable text and visible paint distinct aspects to verify. Font resource subsetting, complete cross-reader complex-cluster extraction, color fonts, and fully editable PDF/SVG text are outside this image repair.

## Verification

The shared fixture covers either order, repeated placements, excess demand, exact PDF and PNG allocations, and the skinny limit. The lightweight Rust probe compiles the live planner and reducer in isolation and reproduces the former 1254 × 1672 versus 1500 × 2000 difference (`20261227T124314420Z-4103-nn8v7c`). The nine touched Rust files parsed and the tracked diff passed its whitespace check (`20261227T124423964Z-9149-55lckf`, `20261227T124424048Z-9150-objkzf`).

The mounted regression exports both page orders in all three formats. PDF.js checks the true image XObject dimensions and physical dpi. Poppler renders PDF page paint. fflate and Sharp read each PNG ZIP member, its pHYs density and stripe samples. JSDOM reads the SVG's physical points and embedded image, then Sharp renders it at the matching pixel size. The independent readers passed a small independently encoded three-format reference and rejected a half-size PDF substitute (`20261227T124539720Z-14039-t06gq9`, `20261227T124539719Z-14038-sqgqmq`). The full application-produced files await the next native live build. The sealed release, its runners, and Site source were untouched.

```sh
repo tools exec --light --language=en python3 -- "$TICKET/print-picture-budget-probe.py" "$LAYOUT_EXPORT" "$TICKET/🗑️generated/print-picture-budget"
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit planned_picture_budget_preserves_affordable_print_quality_in_either_order
export SEMIO_EXPORT_PAGES="$TICKET/🗑️generated/print-picture-output"
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages affordable_adjacent_pictures_do_not_reduce_print_quality_by_page_order
repo tools exec --light --language=en node -- "$TICKET/print-picture-output-oracle.mjs" "$SEMIO_EXPORT_PAGES" "$LAYOUT_EXPORT/🪆️reduce/🧫️fixtures/print-resolution-budget.json"
```

Create the ticket output directory before running the native output test. The negative reference accepts `--substitute-preview` and is expected to fail the PDF dimension check.
