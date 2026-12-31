# 🎛️ Report `ui-3`: the nine points found in the built site

`M` = `🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules`, `X` = `M/../🧪️tests`, `A` = `M/../📦️packages/🟦️typescript/📚️app/🟦️.tsx`

## Done

1. **Explicit address wins** (`M/🌍️conditions/📡️live`, `🟦️.ts`). The reported case was `at=frankfurt`: no station has that id (`frankfurt-am-main`), so the address was unreadable and overwritten. A place now also reads as the beginning of exactly one station id; an address with only `day`, or with an unknown place and a `day`, keeps the remembered place and takes the day. Valid ids already won (tested: open, back, forward).
2. **Title** is composed only in `M/🗺️routing/🏷️title` from route, language and the season the open asset page hands over; nothing reads `document.title` back.
3. **Lakes** are cut out of land and verdict cells with an SVG mask, so they are the sea itself in every theme and in the large map.
4. **Phone fit**: the title block of a depiction (`🔨️modules/🎨️depiction/🏷️annotations`) wraps to the width of the drawing with its dimension line, at least 60 mm; a running time stays on the line of its title. The composed multi-view export sheet is unchanged.
5. **Playback row**: rate, repeat and frame rate keep the width of their words and wrap.
6. **Category tiles**: the name chip may take the tile up to the menu button (`container-type` and `100cqi - 3.25rem`), the extra right padding is gone.
7. **Comparison and playground**: `SeasonPanel dense` is one row (place, date with year slider and Page keys, temperature and daylight, "As drawn"); the disclosure opens the full controls in a pane of at most 45 % of the window height.
8. **Planting window** legend only where a window is drawn.
9. **Side panel** on a desktop stretches to the bottom of its row and scrolls inside it.

Also: two stale cases in `X/🧊️model-viewer-page` (phone media query stub, `siteOutlook` in the camera patch) updated.

## Tests

New or extended: `X/🌍️conditions`, `X/🏷️page-title`, `X/🔤️text-reach`, `X/📱️responsive-pages` (new test file), fixture case `at=frankfurt` in `🧫️fixtures/🌍️conditions`, `🧪️tests/🔤️caption-fit` (footer lines read together).

Passed (`repo test-file`): conditions 29, page-title 12, text-reach 5, responsive-pages 5, season-pages 6, season-exports 7, playground-compose 13, playground-tabs 31, playground-timeline 20, compare-state 8, model-controls 22, model-viewer-page 9, downloads 10, detail-drawing 2, custom-element 4, tag-titles 3, language-selection 10, address-roundtrip 29, direct-detail 11.

`repo typecheck` of the 13 changed source and test files: passed, 0 errors (46 min waiting for memory; blocker `g1-m03-626` reported). The last edit after it is the footer query in `🧪️tests/🔤️caption-fit/🟦️.ts`.

`🧪️tests/🔤️caption-fit` (library, with its PyMuPDF oracle): 14 of 14, parity 7 of 7, after regenerating `🧫️fixtures/🔣️.json` (script `scripts/ui-3/dump-caption-fixture.test.tsx`, run as a temporary React test and removed; a `test-file` run writes into its source snapshot, so the file was copied back).

## Not run

- Other library tests that read depictions (sheet, PDF, DXF, SVG exports), `🧪️tests/🗂️grid-scroll` (the failures of report-ui-2), `X/🗺️address-roundtrip` aside no other routing case.
- No browser look and no site build: the phone fit, the dense row, the tile names, the side panel and the lakes are tested in jsdom only.
