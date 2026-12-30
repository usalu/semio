# Copy-on-write formula cache preview

Worksheet changes now lend their existing post-edit preview to recalculation. The empty edit sequence also lends the original workbook. When an admitted cache mutation has an empty diff, the preview still validates its authority and stays borrowed. The first actual cache write makes one owned copy if needed. Subsequent writes use that copy, and a resized dynamic spill can provide its already owned preview. Callers that already own an editing preview continue using that owner.

An isolated probe compiled the actual cache-write boundary and empty sequence selector with modeled Store values. In a 4,096-cell witness the no-op and refused cache changes copied no cells, the first changed cache copied 4,096 cells, and the next change reused that copy. The no-op path still refused an invalid snapshot. LibreOffice and openpyxl independently verified four language-neutral workbook cases, covering empty edits, worksheet addition, referenced worksheet rename, and a changed scalar dependency. The full XLSX law also checks exact undo and remains pending.

[Native source and LibreOffice probe](./worksheet-cache-preview-native.py)

## Single-pass worksheet cache publication at 09:48 UTC

Worksheet operations now retain the diff and inverse of each admitted cache write during the recalculation preview, avoiding the earlier pass that reapplied the cache mutations to a second preview. The ordinary cell-edit caller still receives its typed cache mutations. Dynamic spill resizing retains its tentative preview because an invalid resize must decline without publishing a partial result. The sheet path still applies those selected resize mutations through the same captured publication logic.

The source probe exercised the actual capture helper with modeled Store values. Two changed caches each generated one captured diff, recorded the correct immediate prior value for inverse, and reused the owned snapshot. An inverse refusal left the published accumulator and preview unchanged. LibreOffice matched five workbook cases, including removal of a referenced sheet with an IFERROR fallback. A direct unwrapped error reference produced a different error spelling in LibreOffice during fixture development, so the final fixture verifies the workbook-visible fallback result across implementations. The full XLSX mutation and undo law remains queued.
