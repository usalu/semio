# Packed deferred-load protocol

Restored the missing message owner from the existing packed schema. The event validator checks the complete shape and paused-stage code; the command validator checks the command discriminant and fields. Both reject unexpected properties and invalid counts. Shared JSON cases compare both validators against Ajv using the existing schema.

All 11 shared cases pass against both the implementation and the Ajv schema oracle through `repo tools exec --light bun`. The focused `repo test-file` run finished with 23 passing and one failing test: its captured snapshot predates the fix for reusing an Ajv instance with duplicate schema IDs. The live test now creates a fresh Ajv instance per schema, and the standalone parity check passed with that correction; the full suite has not been rerun.

A concurrent schema-driven implementation supplied the event guard. The retained protocol now compiles the authored schema for both event and command validation. The current complete packed suite passed 24 tests, including the 11 shared Ajv comparisons.
