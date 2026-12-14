# Delete Breaker Audit Contract

The active ledger uses the root breaker schema. Its closed batch contract now admits the caller's machine, pid, admission reason and note; both breaker and standalone ledger schemas describe the same closed file, link and none restore rows. The caller was not changed.

The ledger appends validated local decisions and reads the requested newest tail. Batch publication remains an atomic replace before delete events. It refuses invalid rows, mismatched counts and identity, and validates all records before retention pruning so a damaged record cannot silently discard protected hashes. Origin and batch-id inputs are constrained before store lookup.

The initial isolated regression failed on the missing `appendDeleteDecisionV1` export. A subsequent light managed Bun run passed eight focused tests with 69 assertions across the caller-shaped schema/Ajv fixture, existing ledger parity and the standalone ledger fixture with an independent Python model. A final light managed rerun passed all eight tests with 75 assertions, including the added refusal and traversal checks (run 20261213T131426855Z-45372-ytc7xu).

The previously blocked attestation test advanced beyond the original missing export but then failed before tests on an independent missing `readRestartV1` export. No replica or real-tree deletion was executed.
