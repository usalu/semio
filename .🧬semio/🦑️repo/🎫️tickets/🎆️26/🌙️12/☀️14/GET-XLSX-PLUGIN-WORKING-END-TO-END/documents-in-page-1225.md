# New, Open and Remove from the bottom bar, in the page (2026-12-25)

Changed in `~/.l/3f08/xlsx-rebased`; the parts that exist there also in `xlsx-work/features-large`. Live sources unchanged. Edit scripts (inputs): `xlsx-work/documents-1225/`.

## Cause

The bar's `create()`, `open()` and `remove()` changed only live's own last-document memory and called `location.reload()`. The open set, which the boot reopens, still named the old document. The recovery panel's "New document" had the same fault.

## Now

| Point | Behaviour |
| --- | --- |
| New document | `newDocument` of File > New, no reload (it now answers `false` when the open document stayed). Without browser storage the page still reloads: nothing is stored there. |
| Choosing a document | `openKeptFile`: front, never twice. |
| Removing the open one | A new empty document first; then every stored copy is destroyed, waiting for this tab's locks. If no new one can be made, nothing is removed. |
| "Forget saved copy" | Now "Delete saved document" / "Gespeichertes Dokument löschen"; the question says that a new empty document opens. |
| Open set | A replaced or closed document leaves it at once (`closedTurn`), and in the browser shell also the folder memory (`left`). |
| Bar list | The device's catalog for this program (as the Files dialog), plus the open document before it is listed. Rename goes to the catalog. So both and both tabs agree. An opened file or a new document is listed now; before, only the autosave folder was. |
| Questions | The bar asks "changes will be lost" only when the browser refuses them (not while saving or before the first save). |
| Recovery panel | Drops every restore memory of the documents it leaves, also for opened files. |

`features-large` has no browser data folder, bar or File > New: it got only the open set's `left` port, the `closedTurn` and the reload laws.

## Point 5 (reload, then Open File kept the old workbook)

Left with the audit agent, which already changed code for it (`audit-fixes-1225.md`: "open cancelled" notice; cause unproven). Not proven solved.

## Laws

- `browser-documents/🧪️tests`: `🧫️rows.json` (ranked again by SQLite), `🧫️actions.json` (bar clicks, no reload).
- Reload sequences: `documents` in `🔣️.json` (New, Open, Remove, each with a reload).
- Journey `site-publisher-1224/journey.ts`: New, type, open the first from the list, reload, check both. Not run (needs the coordinator's bundle).

## Results
