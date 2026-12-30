# Recovery backup single-flight

The stalled-document recovery panel allowed repeated Save activations while the first stored backup was still reading. This launched overlapping backup work and downloads and could let their status updates race. The mounted regression fired two activations before a render; both success and failure cases started two jobs before the fix.

The recovery backup hook now allows one pending save, exposes a busy state and permits another attempt after success or failure. The actual panel disables its Save action while busy and exposes the localized Working status. The neutral fixture covers both outcomes and SQLite independently states the one-start expectation.

Validation: the mounted single-flight, notice and recovery-scope suites plus the real memory-store stored-file suite passed 11/11 across four files. The single-flight test mounts the real hook with an asynchronous work double; it does not mount the full shell or a live picker. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-backup-single-flight-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.
