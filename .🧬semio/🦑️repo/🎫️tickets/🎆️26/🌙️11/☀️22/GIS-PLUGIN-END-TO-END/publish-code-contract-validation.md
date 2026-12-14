# Publish Code Contract Validation

The closed attestation schema and TypeScript type now accept optional nonnegative integer `publishCode`, preserving omission. The schema does not accept `capabilities` or other unknown fields. Its unbounded nonnegative integer matches the Rust writer's `Option<u64>` more closely than the existing safe-integer Count limit.

The shared fixture covers absence, zero, 2, the maximum safe JavaScript integer, negative, fractional and null values, and rejection of `capabilities`. Rust and TypeScript record tests exercise validation and read/write round trips; the Python oracle consumes the same vectors when its existing optional jsonschema dependency is available.

- In-memory Ajv comparison against the schema with the new property removed rejected 2; the updated schema accepted it (managed light Node, exit 0).
- The in-repo TypeScript validator and Ajv independently agreed on all eight vectors (managed light Node, exit 0).
- The focused managed test-file suite failed before tests ran: the unrelated replica ledger does not export `appendDeleteDecisionV1`. Its source snapshot was d551f2664775; 0 tests passed.
- Python's managed environment lacks jsonschema; the new Python oracle and Rust tests have not executed. Large Rust compilation was held while the signed Hub build runs.
- The test-file command automatically promoted the entry and runtime implementation snapshots before execution, despite the no-promotion instruction; no explicit promotion was requested.
