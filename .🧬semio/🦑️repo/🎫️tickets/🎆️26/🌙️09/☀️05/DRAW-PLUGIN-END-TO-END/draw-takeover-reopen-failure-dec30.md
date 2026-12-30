# Failed takeover reopen releases unused ownership

After a tab obtained an editor epoch, a failed reopen of the still-selected document left the epoch held without a program binding. The shell's forced-role path does not record that claim as a new claim for its own cleanup. An independent real-writer-registry regression failed for an unbound claim before the fix; an already-bound claim was correctly protected.

The takeover coordinator now asks the existing writer registry to release an acquired epoch on any reopen failure. That registry serializes the check and keeps an epoch owned by an attached program. The original error is still reported. The neutral fixture covers both bound and unbound claims, checked independently with SQLite. A second deterministic test uses the real memory store and two tab instances to verify that another tab can claim after the failed reopen.

Validation: the coordinator, mounted save-state and adjacent handover suites passed 30/30 across three files. The two-tab test uses a simulated lock manager and channel; it is not a real browser or full shell failure run. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-takeover-identity-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.
