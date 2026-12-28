# Fleet restore mismatch diagnostics

The install restore refused the active pack with the same empty refusal values for a portable fingerprint mismatch and any publisher scan mismatch. The restore check now reports the first field in the existing comparison order and the publisher and restored values. Only safe nonnegative integers and SHA-256 digests are emitted; malformed restored values are represented by `invalid`. The portable fingerprint still precedes the scan, and the scan digest is still compared only for matching store roots. The refusal key, rollback and fallback remain unchanged.

The diagnostic shape is specified in the fleet-fetch JSON schema. The language-neutral vectors cover every field, equality, store relocation, and malformed values; the TypeScript test compares field selection with SQLite and validates emitted differences using Ajv. The existing isolated restore test also checks the event values and cleanup.

Verification: `repo test-file` was initially blocked by capacity admission and cancelled. A retry through `repo tools exec --light bun -- test` passed the isolated vector test (1 pass, 25 assertions), including SQLite and Ajv, and the filtered existing restore test (1 pass, 5 assertions, 43 filtered). The filtered restore used an isolated fixture; no live restore was retried.
