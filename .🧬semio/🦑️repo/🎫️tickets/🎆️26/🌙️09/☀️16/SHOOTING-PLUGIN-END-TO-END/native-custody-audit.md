# Native Capacity Custody Audit

The raster log reports `Custody(InvalidData)` for grant `89dded4feb8e28821ef098228d4d7417` held by PID 13225. The current native receipt monitor wraps failed `AdmissionReceipt::check` errors with that grant and PID. It retries only absent observations and `WouldBlock` within the custody window; `InvalidData` ends custody immediately.

The current check labels its validation stages, including holder sampling, ledger transaction, grant read, ledger identity, stable reservation, holder freshness, rebuild scope, revision and attachments. The logged error contains no stage label, so it does not identify which check failed. It may have come from an older compiled receipt implementation or a currently unlabelled nested error; the log alone does not establish a protocol/schema mismatch or stale data.

Do not delete or alter grants or bypass custody. Establish the exact running binary and retained grant/ledger evidence, or reproduce with the current stage-labelled implementation, before selecting a correction. No compilation or production edits were performed in this audit.
