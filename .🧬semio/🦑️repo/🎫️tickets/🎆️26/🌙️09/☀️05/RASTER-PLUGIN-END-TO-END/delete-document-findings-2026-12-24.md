# Deleting a browser document: what exists (raster-content, 2026-12-24, by reading)

## l2n (and l2, l3): nothing to delete from
- The shell has **no list of the browser's documents** (no `🗃️browser-documents`, no `🗂️local-documents`, no browser folder in the store worker).
- On the static site documents live in IndexedDB `semio-static-store` (ticket `site/routes.js`): stores `documents` and `owners`, both keyed `<folder uri>\n<documentId>`, and `blobs` keyed by content hash. The route has GET, PUT and the first-copy steps; **no delete and no list**.
- The shell only remembers, per program, which document it bound (`📎️local-folders`). A new document leaves the earlier record unreachable. Guest tile pins (`semio-blob-cache`) are never collected.

## Live already has most of the feature (written 2026-12-24 11:04, not in l2n or l3)
- `ShellHost/🗃️browser-documents`: list, open, rename, backup, **Delete with an `alertdialog` confirmation naming the document, EN and DE, "cannot be undone"**, reachable by keyboard.
- Storage port `BrowserDocumentRecordsV1` over `semio-browser-documents` (`🏪️store/👷️worker/📁️folder/🌐️browser`): `remove` deletes head and archive and appends the event in one transaction, then releases the blob holder. The open document is removed after a reload (`sessionStorage`).

Missing there against the task: an entry in the file menu; showing the freed storage (`head.bytes` is at hand); another tab: the delete is **refused** ("open in another tab"), not closed there with a notice; tests for reload during deletion and storage failure were not checked.

## Choice
- **A (recommended):** no delete in version 2 (release note: only clearing site data frees storage). The next build takes live's browser documents, and I add the three missing points against live.
- **B:** port live's feature into l2n. It spans the store worker's folder, the shell and the static routes; more than an hour by reading alone, into a frozen tree, unbuilt.
- **C:** a delete for the static store only (`routes.js` + a dialog in the loader). Quick, but a second implementation outside the shell's UI and ports, to be thrown away.
