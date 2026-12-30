# "Save as file" left out imported byte files

## Cause

The store records a drawing's byte files only from the reference lines it is told: edit envelopes (images) and `references` on `localDocumentArchive`. No shell write sent `references`, so an imported model was never recorded: `store.references(id)` stayed empty, the saved file, a copy and a derived drawing had none, and the import's temporary holder was never released.

## Fix

- Every archive write names the byte files the running document uses (`archiveByteFileLinesV1`, several lines past 94 files): autosave, the verified attached write, the folder keep, the store write before an example switch, the storage-limit and unstored file.
- The browser store records named files even when the bytes are unchanged; `library.file` and `duplicate` refuse when one cannot be read.
- Recovery "Download backup" saves the library's drawing with its files (`storedBackupV1`).
- "Open file…" hands a document archive to the shell's import.

## Open

- A shell that keeps documents in folders, not in the browser library, still downloads the bare folder archive as its recovery backup. The published site uses the library.
- The files of an earlier history state stay recorded only if some write saw them as current.
- Whole-history queries still refuse a history with a `Load` record (see `returning-visit-example-switch.md`), so "Export Document" of such a drawing is expected to fail until the Rust query walks it.
- `🏪️store/🌐️browser-store/🧪️tests/🟦️.test.ts` fails on a notice text that differs from its oracle (not touched).
