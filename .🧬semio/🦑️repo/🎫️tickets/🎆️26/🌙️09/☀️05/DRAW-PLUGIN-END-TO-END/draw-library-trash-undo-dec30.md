# Undo while restoring another document

After deleting one document, restoring a different item from Trash cleared the recent deletion's Undo action even though that document remained deleted. The mounted regression using the real in-memory browser store reproduced the lost Undo; restoring the same document correctly cleared it.

The library now clears Undo only when the restored document is the one it refers to. The neutral fixture covers both identities, checked independently with SQLite, and the different-document case uses Undo to restore the original and verifies both real store entries.

Validation: the full mounted library integration and adjacent suites passed 86/86 across seven files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is mounted jsdom and in-memory storage, not a live device or IndexedDB run.
