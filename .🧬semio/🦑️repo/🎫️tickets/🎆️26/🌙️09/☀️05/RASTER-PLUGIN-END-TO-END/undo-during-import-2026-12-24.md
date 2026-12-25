# Undo while an import runs (l2n)

Apply in this order on `l2n`: `long-operation-rebase-queued-laws.patch` (`8284ddca…`), then `undo-during-import-on-queued-laws.patch`. Dry-run clean, not compiled, not run.

raster-build's lines checked: ordinary commands queue behind the import, undo is not queued (`edits-during-import-2026-12-24.md`).

- Undo cancels the newest preparation of the same actor that has published nothing (`cancel_unpublished_preparation`, asked first in the history route). Nothing older is undone; the next undo works as usual; a cancelled import is in no history, so redo cannot bring it back. The queue is untouched.
- A queued command made during the import stays queued and runs after it, cancelled or not. Unlike l3, undo cancels the running import even when a newer command waits behind it.
- Once the import has published anything, undo is the ordinary history undo (which makes a still-running publication stale, as before).
- The progress preview of the image and JSON import now says in EN and DE that changes are applied after the import and that cancel and undo stop it. Whether the web progress panel shows preview text was not checked.
- Laws (`🔁️import-rebase`): stroke, import, undo, undo; a waiting stroke survives the cancelled import; the earlier laws restated (queued edits, undo cancels). No law for an import that fails; JSON strictness is no longer covered by a law, since undo cancels instead of moving the document.
