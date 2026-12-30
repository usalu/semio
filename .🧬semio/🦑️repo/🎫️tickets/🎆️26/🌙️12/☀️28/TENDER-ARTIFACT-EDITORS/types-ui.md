# Position types in the UI, print output and tables

## Implemented

- `positions.ts`: labels (en/de), uncounted sum, alternative groups and next variant, `swapAlternative` (one splice event), type filter.
- Grid: type badge, note rows, muted parenthesized uncounted amounts with "not in total" / "nicht in Summe", "Note" action, type filter, search by type label.
- Position dialog: type select, group field with suggestions, variant number, validation (unique variant, alternative needs a base), "Use this alternative".
- Footer, Costs, HTML preview, price table, import inspection: uncounted sum and labels.
- PDF and Layout: type label, notes, parenthesized amounts, uncounted summary line. Layout reads edited note title and text.
- XLSX: columns `Provisional`, `Alternative group`, `Variant` (only when used), totals formulas exclude uncounted rows, extra `Project` row for the uncounted sum.
- CSV: columns `provisional`, `group`, `variant` (only when used). Supplier table mapping accepts them and note rows.
- Bid report: labels, notes, parenthesized amounts, uncounted row; offers take the type flags of the estimate. Source review workbook: note role, type label, parenthesized stated amount. Export comparison: field names.
- Demo project (both languages): Oak parquet base 1, Linoleum alternative 1.1, one note, one provisional position without total. Net total is unchanged.

## Verified

- `node --test 🧪️tests/position-exchange.test.ts`: 8 pass. Decimal.js, d3-dsv and pdfjs as independent readers; round trips of CSV, XLSX, PDF and Layout, including mixed VAT and unpriced invitations.
- `verify-position-types.py <folder>` (output of the test with `TENDER_POSITION_OUTPUT`): openpyxl reads columns, number formats and cached totals. Formulas are recalculated, also after editing quantities, by a small evaluator in that script.
- `node 🧪️tests/position-types.mjs <site>`: passes at English 1280 px and German 375 px: create each type and a note, swap, undo, reload, filter, Costs, Preview, export and reimport of tendering/CSV/XLSX/Layout/PDF, axe clean, no horizontal overflow. Also called from `browser.mjs`.
- TypeScript strict check of `app.ts`.
- Screenshots reviewed; fixed note text alignment, hint spacing, wrapped amounts and codes in the phone preview.

## Not passing or not covered

- The Python `formulas` engine used by the existing scripts is not installed (no offline package). Excel and LibreOffice are not available either, so no third-party engine recalculated the workbooks.
- Unit tests at the last full run: 849, 10 failures outside this task, in files changed concurrently by the locale work (date and number grouping in print output, `pasteCells`): `order-pdf`, order Layout and publications, `precise-pages`, `alternative-publication`, `model.test` paste.
- `browser.mjs` does not run through: concurrent changes break it (manifest file handlers, `dialog output` now matches two elements, `importSelection`, peer sharing, a GAEB total warning on one fixture). I ran a scratch copy that skips those to reach later steps and updated two demo-dependent counts (18 priced rows, row index 25).
- No automated test for the labels in the source review workbook, export comparison, bid price table or import inspection.
- Changing a position between normal and typed changes the Layout structure, so "apply edits to original Layout" asks for a new export. Swapping alternatives is preserved.
- SIA, ÖNORM and GAEB codecs were not touched or verified here.
