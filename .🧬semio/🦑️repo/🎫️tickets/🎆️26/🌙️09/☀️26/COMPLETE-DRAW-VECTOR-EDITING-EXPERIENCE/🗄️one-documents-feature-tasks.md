# 🗄️ One documents feature: tasks after the release

24 Dec 2026, read from `🗄️browser-storage-lines.md` and `💾️browser-store.md`; theirs is still not in this tree. Nothing run. Order = order to do them.

| # | task | done when | needs |
|---|---|---|---|
| 1 | Receive g1-m20's line with exactly one browser store on (theirs is on by default without hub and `S_DATA_DIR`) | a saved drawing is listed once, one database is written | sync on |
| 2 | Write their `BrowserDocumentRecordsV1` port (head, archive, commit, remove, append, events) over `semio-local-documents` format 1 | their tests pass on our database; documents of the release open unchanged | 1 |
| 3 | Answer the store worker's folder requests from that port; remove the `browser` binding kind and `semio-browser-documents` | one transport, one database | 2 |
| 4 | One library screen on their catalogue, keeping duplicate, restore of deleted, thumbnails, file open/save | component tests and the "documents" journey pass | 3 |
| 5 | One ownership rule: our claim with epoch and explicit take-over; refuse to write without Web Locks or database claim | take-over rounds 20/20 under load; no last-writer-wins | 3 |
| 6 | Events as the source (project rule): list, rename, delete stay event + projection in the common port | projection rebuilt from events in a test | 2 |
| 7 | Take their unsupported-browser notice, no-JavaScript text, download-size text and language preselect into the static site | EN and DE pages show them | 1 |
| 8 | Language-neutral contract of the port (schema, fixtures) run by both implementations and one third-party IndexedDB stand-in | same outputs | 2 |

## Open on our side, independent of the merge

- A tab closed within about 120 ms of a gesture can lose that gesture (accepted for the release).
- Rust `PersistenceBinding` has no `browser` (falls away with task 3).
- Draw's thumbnail export is not called.
- Panels outside the canvas stay clickable during a hand-over.
- An app without a viewer opens nothing while another tab holds the document.
- Format 1 freezes at release: every later format ships an upgrade step.
- Whether their backup contains the images, and whether drawings without images ask `persist()`: not checked.
