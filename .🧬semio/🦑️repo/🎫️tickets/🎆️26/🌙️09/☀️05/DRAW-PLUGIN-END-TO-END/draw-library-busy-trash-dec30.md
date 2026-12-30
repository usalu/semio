# Trash actions during a pending library operation

While a file operation was pending, the library's shared operation gate ignored another mutation, but Undo and Trash mutation controls still appeared enabled. The mounted real-memory-store regression reproduced this mismatch with an open permanent-delete confirmation.

Undo, Restore, Delete forever and its confirmation now expose disabled state until the pending operation finishes. Keep and cancellation remain available. The neutral fixture covers all four controls; SQLite independently specifies the expected busy state, and the test then uses Undo and verifies the document is restored in the store.

Validation: the full mounted library and adjacent suites passed 100/100 across seven files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is jsdom/in-memory storage with a controlled file port, not a live picker test.
