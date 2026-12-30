# First-page PDF fidelity audit

## Channel-28 POC

The `fdfe09c3d889` source declares a 400 × 500 point first Demo page. On the first page with that integer extent, the pinned PDF writer emits a 400 × 500 point MediaBox, SVG writes 400pt × 500pt with the matching viewBox, and PNG at 72 dpi emits 400 × 500 samples with a density chunk. The pinned encoder rounds fractional PDF and SVG page dimensions up. The later live fractional-page correction and exact ISO A4 authoring are outside this POC.

The PDF, SVG, and PNG export paths share the underlying glyph-outline geometry. PDF additionally writes searchable text in invisible render mode and marks semantic clusters with the authored font family and style. Its embedded font supports the invisible text resource. It does not determine the visible outline paint.

## Reproduced descriptor mismatch

The [PDF encoder](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs:231) identifies the embedded Type 0/descendant font as `LayoutSans`. OpenType.js reads the actual `MapLabelSans.ttf` font program as `Anta-Regular` with 2048 units per em. The actual bounding box normalized to PDF coordinates is approximately `[-70.8 -260.7 1365.7 960.0]`, while the PDF descriptor declares `[-200 -300 1200 1000]`. It under-reports the font’s rightmost extent. The declared ascent, descent and cap height are `900 -250 700`, while the corresponding normalized font metrics are approximately `959.961 -260.742 694.336`. The current live and pinned fonts are byte-identical with SHA-256 `6e9112853217f39bc753c94ab0f16fd7dc57fa56003cfb981b0bb7b0c514487f` (run `20261227T075842168Z-3571-osawzt`). [Adobe font descriptor and glyph coordinate references](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/pdfreference1.7old.pdf#page=457)

The independent [reader witness](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/first-page-pdf-font-oracle.mjs) used pinned CMaps, pinned font bytes and pinned descriptor fields in a small assembled PDF. It also wrote the same first-page text geometry into SVG and rendered it to PNG through an independent Canvas path. The PDF, SVG and PNG witnesses all observed ink bounds `[10,41,75,52]` at 72 dpi. PDF.js extracted “Hello layout” and the marked-content scope with both descriptors. With the pinned descriptor, PDF.js reports the embedded resource as `LayoutSans` and the undersized font bounding box. The corrected witness reports `Anta-Regular` and a containing integer box `[-71 -261 1366 960]`. It keeps the same observed PDF paint and extraction. PDF.js obtains ascent and descent from the font program, so its public text metrics matched across the two witnesses. Run `20261227T075818813Z-2098-txi1nx` verifies these results. The witness is separate from application-produced downloads.

The narrow repair is to bind one private PDF descriptor to the immutable embedded face. Use its PostScript name for the font resource, scale metrics by 1000 divided by units per em, and round lower bounding coordinates down and upper coordinates up for readers reporting integer boxes. Preserve the authored family in marked content and retain the existing invisible CMap, synthetic widths and text projection. Add an independent inspection test for the emitted FontFile2 and descriptor and a raster/extraction comparison for the same first page.


## Live descriptor repair

The live [bundled face owner](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️scene/🔤️text-fonts/🖋️bundled-face/🦀️.rs) binds the same immutable bytes used by Layout to the font’s PostScript name and native metrics. The [PDF descriptor formatter](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🔤️font-descriptor/🦀️.rs) scales the metrics to PDF units and rounds the font box outward. The PDF font dictionaries and font stream use the same face. The authored family markers, synthetic `DW 1000`, invisible rendering mode, CMaps and outline geometry are unchanged.

The compiled production descriptor matched the neutral fixture in `20261227T080121973Z-12529-idut92`. An isolated build with ttf-parser checked its metadata against the actual immutable font program in `20261227T080252909Z-17374-5u4trz`. PDF.js and OpenType.js accepted that live-formatted descriptor in the same first-page witness, with the expected name and bounding box and unchanged text extraction, observed text height and visible PDF paint (`20261227T080140961Z-13530-v5ws3i`). The sealed POC source remains as audited.

The native integration test reads the exported PDF’s FontFile2, checks the font names, and compares the embedded face’s metrics to its descriptor. It is staged for execution in the full app test suite.

```text
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages pdf_semantic_font_descriptor_matches_the_embedded_face -- --exact
```
