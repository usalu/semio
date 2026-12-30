# Browser spreadsheet paste from HTML-only clipboard data

The shell previously read only the clipboard's plain-text lane. A browser event carrying an HTML table without that lane sent no spreadsheet text. The mounted capture tests reproduced five missing table values in `20261228T082900639Z-21973-qvlqv7`.

The browser now reads the first table in an inert template when the clipboard supplies no plain text or files. It sends a quoted tab-separated rectangle through the existing paste command. The rectangle retains merged-cell placeholders, blank cells, Unicode, quotes and line breaks. It omits scripts, styles, templates and nested tables. Both input and output have the clipboard's 1 MiB budget, and the expanded grid has a 16,384-cell budget. The browser continues to prefer ordinary plain text and routes clipboard files through its existing media path. This change covers browser system clipboard events.

All nine mounted tests passed in `20261228T083010963Z-24913-inprey`. lxml, Python CSV and openpyxl independently verified the authored cases in `20261228T083023448Z-25441-q5dzzg`. A managed Chromium instance wrote and pasted a genuine system clipboard item whose only type was `text/html`. The real browser adapter returned the exact quoted cells in `20261228T083301584Z-31870-8kd6bi`. The six-entry browser closure passed over 2,079 sources in `20261228T083151687Z-28934-db1rej`.

The receipt-pinned localized user journey now checks the same clipboard route through the worksheet, then verifies the saved file. The latest journey discovery passed. The full XLSX runtime and native host clipboard remain to be verified against a fresh release.

The combined HTML and existing media clipboard suites passed all 21 cases in `20261228T083604692Z-39328-8i5unm`. The updated HTML cases exercised the full 16,384-cell rectangle and refused a quoted text payload that exceeds the byte limit after escaping.

Menu paste now uses the same bounded adapter when clipboard permission is already granted and there is no plain text. The focused case reproduced the missing fallback in `20261228T083839141Z-45734-d7m1w9`. All 23 HTML and media cases then passed in `20261228T083918351Z-47315-6zp7un`. A genuine Chromium HTML-only clipboard item worked through the asynchronous menu adapter and the keyboard event in `20261228T083933002Z-48006-516qct`.
The final 24-case run `20261228T084026808Z-50575-8c0det` also checked that menu paste leaves images to the media port and declines a too-large HTML blob before reading it.

Pages readiness now includes the localized workbook journey as a required fifteenth lane. Discovery listed it in English and German. The matrix verifier accepted all 15 matching successful results and refused a missing or failed localized result. See `20261228T084255031Z-56345-yk8joh` and `20261228T084255032Z-56344-j2ntzx`.

A red test reproduced an unusable external HTML clipboard entry reusing the previous retained cut in `20261228T084539951Z-62198-wkezwm`. The browser operation now distinguishes a refused external clipboard read from an absent read. The shell reports the refusal in English or German and leaves the worksheet alone. All 25 clipboard cases passed in `20261228T084633015Z-64510-annb3c`.
