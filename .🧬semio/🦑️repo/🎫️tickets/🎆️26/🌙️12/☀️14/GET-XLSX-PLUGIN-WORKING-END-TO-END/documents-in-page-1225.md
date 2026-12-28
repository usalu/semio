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


## Live browser controls, 2026-12-27

The live ShellHost browser band now uses the real document transfer and catalog routes. New queues `documentTransferRef.current.newDocument()`, the list opens `LocalDocumentsDialogV1` over `localCatalog.documents`, and an accepted recent or dialog selection passes the exact catalog record to `openKeptFile` without a page reload. A legacy autosave row is opened directly only when one catalog entry matches its document ID, current program and folder; an unknown, foreign or mismatched copy instead produces an EN/DE warning and opens the catalog. This distinguishes dispatch acceptance from successful publication: `openKeptFile` still owns validation, cancellation, failure notices, attachment cleanup and unshown-instance retirement.

The browser action adapter cancels superseded work, serializes the following transfer until retirement settles, rejects stale catalog records and owner changes, and aborts in-flight work on session change or unmount. It keeps the existing non-browser dialog open route. The status, cancellation, recovery and last-picture paths now use the current runtime's actual browser attachment folder, rather than assuming every kept workbook uses the autosave folder. The existing active-document delete/reload path is not changed by this slice; safely deleting every copy and the end-to-end reload journey remain open.

The new language-neutral fixture passed an independent SQLite owner/folder query; the focused Bun suite passed 23 tests including cancellation, owner replacement, unknown records and existing attachment-state laws. Mounted tests against the production adapter, actual browser band and shared dialog passed six EN/DE, unmount and session-retirement cases. The pre-existing browser component suite passed 13 tests. An existing duplicate attachment test was repaired to read the live fixture shape. Bun transpiled the live ShellHost and adapter with externals; this is a syntax check, not a frontend bundle. `repo typecheck` did not acquire admission and was canceled; blocker `g1-m11-930` records the queue delay. No fresh release, mounted full ShellHost session, real browser workbook journey, or reload persistence result is claimed.


## Active delete containment and archive dependency, 2026-12-27

The active-document delete path was defective: after confirmation it forgot recovery metadata, queued one folder key and reloaded before any replacement was known to exist. It also left catalog and other copies outside that operation. Until a durable cross-store deletion authority exists, this action now refuses with an EN/DE explanation and leaves the document, recovery metadata and page intact. A stale pending-reload deletion is no longer replayed. This is containment, not a completed in-page delete. The normal New transfer now reports whether its new document actually published and accepts an abort signal; existing callers retain their normal behavior.

A separate browser-folder prerequisite now captures at most a declared 1 MiB saved copy and conditionally removes it only under Web Locks after comparing its head and exact bytes inside one IndexedDB transaction. It refuses held, changed, unsupported and unlocked-environment cases. This primitive does not retire the separate catalog or all document copies and is deliberately not wired as a complete document deletion. The neutral fixture, Ajv schema, SQLite oracle and browser-folder Bun suite passed; an isolated headless Chromium context with fabricated records verified actual IndexedDB and Web Locks for a held copy, same-size changed bytes and exact unchanged deletion. No real browser document data was touched. Eight mounted production-adapter tests and 14 browser-component tests passed, including explicit confirmation and EN/DE fail-closed behavior; nine New-document helper tests passed. Typecheck and the full mounted workbook journey remain unverified. Blocker `g1-m11-931` records the required durable cross-store retirement and recovery protocol.

A separate live build dependency was missing: saved-state `📏️document-size/🟦️.ts` imported an absent `🧮️archive.ts`. The source owner has been restored from the staged archive-measurement behavior, using the live wire codec's authoritative member limit. Both previously blocked Bun suites now pass (five tests); the dedicated document-size Vitest suite passes nine boundary, codec and reopen tests. This fixes the live import but does not establish a fresh production bundle or deployment.
