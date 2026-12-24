# Export hardening (23 Dec 2026)

Nothing here is compiled or tested. No test was run to completion: the red run never got build capacity and was cancelled,
so no law has been seen failing.

## Done (written only)
- Refused cards: loss `layout.export.card-refused.<issue code>`, subject = card frame id, from `export_losses` (all drawing
  formats); report line EN/DE with the card's own issue text (`LayoutExportLoss.en/de`, transient JSON schema updated).
- Interchange PDF writer (composer path only; the editor command uses the retained job): one card turn at a time with
  cancellation and progress (`card_scene::draw_checked`).
- One cursor over card slots (`card_scene::next_card`), used by `prepare_one` and the export job.
- STEP: contours of a card computed once, one job turn per advance.
- Loss `layout.export.other-pages-omitted`, subject = page id: editor job only, png/svg/step of a multi-page document without
  a chosen page; EN/DE.
- DXF/DWG action descriptions corrected (EN/DE).

## Audit claims found wrong
- PDF fonts: visible text is filled glyph outlines of the shaped face; LayoutSans carries only the invisible text layer.
- PNG/SVG without page id: the editor exports the active page, not page 1.

## Open
- Export of all pages or a page range (all formats); zip for multi-page PNG/SVG.
- Image pixel budget adds up over all images and fails the export (confirmed): downscale per image, record a loss.
- PNG scale/dpi beyond 2048 px; bleed, TrimBox/BleedBox, crop marks.
- Interchange session (`interchange/🧵️export`, not my area) keeps no drawn cards for DXF/DWG: an evicted card redraws
  in one blocking turn loop.

## Tests that matter
- `semio-s-artifact-layout-layout-io --lib`: `card-scene/🧪️tests` (4 laws: refusal loss, one card record a turn, one
  flatten per STEP card, PDF cancel between turns) and `--test interchange`.
- Blueprint transient tests (report grouping and refused-card lines).
- `semio-s-artifact-layout-layout-engine-export` tests, export-tool-job tests.
