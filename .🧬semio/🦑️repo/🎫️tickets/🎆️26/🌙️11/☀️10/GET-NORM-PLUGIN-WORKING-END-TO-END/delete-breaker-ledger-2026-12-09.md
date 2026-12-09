# Delete Breaker Ledger (2026-12-09)

The replica, restore, intent command and garbage collector imported a ledger absent from the shared tree. Read-only history contained no tracked file at the ledger path and no earlier implementation of its trash-hash export. The checked-in delete-breaker JSON schema and existing callers/tests define its contract.

Restored atomic immutable intent and batch publication, strict identity and record validation, ordered batch listing, 24-hour trash hash retention and expiration pruning. Invalid or damaged batch records fail closed during reclamation rather than allowing retained content to be silently collected. The new focused ledger tests cover intent expiration, retention, restore records, invalid identities and malformed batches.

Verification through repo's light Bun runner: new ledger tests 2 passed; existing integration tests for trash and restore, intent CLI, and share-breaker with declared intent each passed. The ownership import check and full test suite were not run here.
