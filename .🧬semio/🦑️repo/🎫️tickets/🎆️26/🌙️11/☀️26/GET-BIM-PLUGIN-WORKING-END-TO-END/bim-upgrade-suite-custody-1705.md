# Upgrade producer custody and invocation

The full browser suite now captures the upgrade coordinator, browser producer, compact server, runtime, retained-byte and wall-comparison helpers. The upgrade coordinator reopens the browser proof source cut under its managed source origin, verifies the archived suite, captures the same authored identity, imports the captured coordinator, and verifies the capsule around each cohort and around proof publication. The upgrade proof carries the browser suite SHA-256 and the Pages installer compares it to the browser proof. A missing or changed helper fails capsule verification.

Run only after candidate and full browser proof exist, with absolute paths and exact pins:

`SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/upgrade-proof-run.mjs <committed-root> <current-root> <compact-candidate> <work-directory> <new-proof-path> <baseline-json> <baseline-sha256> <candidate-receipt-sha256> <browser-proof-json> <browser-proof-sha256> <candidate-source-origin> <guarded-build-json> <guarded-build-sha256>`

The runner selects committed then current, each English and German. The current historic baseline pin remains documented in the release continuation; paths and hashes must come from the actual candidate and browser proof. The source origin comes from its source receipt, not its temporary held root. No automation call to this coordinator was found in the ticket beyond its own CLI and test imports. A changed suite file requires a new browser proof and recapture before speed and upgrade evidence.

The prior producer imported a missing browserRuntime export. The governed runtime helper was restored and its no-browser test passed in `20261230T170201612Z-33851-eseirm`. The final focused suite and synthetic install passed 15 tests and 69 assertions in `20261230T170452629Z-41568-h10crx`. These do not execute historical browsers or prove that either old cohort supports the native JSON export used for semantic continuity.
