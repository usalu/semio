# Portable import handoff

After a portable archive is picked, the library hands it to the shell's openArchive port, which does not accept an AbortSignal. Cancel previously remained offered during that non-abortable handoff, even though it could not stop the import and could hide a subsequent error. Both mounted success and failure cases reproduced the misleading control before the fix.

The library withdraws Cancel when it hands a portable archive to the shell and continues showing progress and reporting failures. Cancellation before a picked file arrives remains supported, and the separate browser-library import still receives its AbortSignal. The neutral fixture covers handoff success and failure, checked independently with SQLite. The mounted regression uses the real in-memory library with a controlled shell import port, not a live picker or full import runtime.

Validation: the full mounted library and adjacent suites passed 92/92 across seven files, including existing cancellation-before-selection cases. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.
