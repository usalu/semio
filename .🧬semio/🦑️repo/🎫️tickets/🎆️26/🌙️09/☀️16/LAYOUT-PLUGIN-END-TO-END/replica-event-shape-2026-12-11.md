# Replica Event Shape

Read-only inspection of g1-server segment 304 at byte 649513 found keys and types only: `base: string`, `bytes: integer`, `executable: boolean`, `hlc: string`, `kind: string`, `operation: string`, `path: string`, `sha256: string`, `version: integer`. No event values, payload, signatures, or credentials were recorded.

The local journal schema defines a closed PutEvent with the same keys except `kind`; `additionalProperties: false` rejects that extra field. The reader calls the closed Event validator before applying a record. An independent AJV check of the record in memory returned invalid as read and valid after removing `kind` in memory; no store record was changed. Thus `kind` is the sole schema obstacle for this record.

The store has fleet install and darwin-arm64 green artifacts, but this inspection did not establish that any artifact is an authenticated compatible replica bridge or staged upgrade. No store or replica mutation was performed.
