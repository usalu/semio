# Library export cancellation handoff

Library export first prepares bytes through an abortable read, then hands them to a file-save port that cannot accept an AbortSignal. The UI previously kept its Cancel button during the latter stage, although pressing it could not stop the file operation and could suppress a later write error.

Cancel remains available while bytes are prepared and is withdrawn when the non-abortable file-save stage starts. A failure at that stage remains visible. The language-neutral fixture covers successful and failed saves; SQLite checks the expected alert. The mounted test uses a real in-memory browser library for bytes and a controlled file-save port. Both cases failed before the change.

Validation: the full mounted integration and adjacent suites passed 88/88 across seven files. Existing coverage also verifies cancellation before byte preparation prevents a file save. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is not a live native picker or IndexedDB test.
