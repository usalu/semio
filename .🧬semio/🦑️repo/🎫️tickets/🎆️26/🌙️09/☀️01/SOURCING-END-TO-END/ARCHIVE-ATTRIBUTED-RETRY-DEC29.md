# Attributed archive load retry

The mounted `applyLoadDocumentEffect` failure notice previously offered a retry by explicitly dropping the operation from the same archive effect. For an attributed `load-operation-document`, that bypassed the exact operation-origin owner and could not reacquire the consumed selected-file attachment claim. A retry could therefore apply the old archive under a newer owner.

Attributed failures now show the existing localized load-failed notice without an unowned retry. This check also covers an effect carrying an origin when a caller omitted the separate operation argument. Direct, unattributed document loads retain their existing retry. Restoring a retry for an attributed effect requires a fresh exact producer operation or a retained one-shot attachment and origin lease through the retry; this change does not invent that authority.

The language-neutral cases use SQLite as an independent expected-result oracle. The mounted host load test reproduced the attributed retry before the change and now verifies its absence alongside direct-load retry. The host, mailbox and dispatch suites passed 37 tests and 194 assertions. Native and browser runs were not started; archive replay coverage remains explicitly unavailable where original-byte authority is missing.

A further real host-route case verifies that an effect-carried origin remains non-retryable even if a caller omitted the separate operation argument. The final host outcome suite passed 26 tests and 132 assertions.
