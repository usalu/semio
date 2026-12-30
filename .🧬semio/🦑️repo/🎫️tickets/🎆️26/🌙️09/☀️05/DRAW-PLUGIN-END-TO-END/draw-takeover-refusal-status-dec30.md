# Takeover failure feedback

When the tab could not acquire a Web Lock, the takeover coordinator reported the error only to the console. The save-state action re-enabled without telling the user that takeover had failed. The deterministic neutral current-document case reproduced the missing status; a stale result correctly did not affect the new document.

Claim-stage failures now set the existing generic retryable busy status only while the same document remains selected, and still report the original error. Reopen-stage errors retain their existing handling. A mounted save-state test uses the real browser-tab handover implementation with a lock manager that rejects with SecurityError; the retry action remains available. The neutral fixture covers current and stale selection and SQLite independently checks the expected status target.

Validation: the coordinator, mounted save-state and adjacent handover suites passed 33/33 across three files. The mounted test uses a simulated lock manager, not a real browser permission denial. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-takeover-identity-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.
