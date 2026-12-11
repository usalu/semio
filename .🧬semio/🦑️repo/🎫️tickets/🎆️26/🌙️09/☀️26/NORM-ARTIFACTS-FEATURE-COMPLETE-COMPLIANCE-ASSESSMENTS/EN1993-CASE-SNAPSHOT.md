# EN 1993 Case Snapshot

The snapshot stores shared compliance `CaseRow` values under `cases`; new examples start with an empty collection. JSON Schema, Rust, TypeScript, GraphQL and protobuf declarations describe the collection. EN 1993 snapshot assets and before/after mutation fixtures include the required empty collection. A populated case fixture covers numeric and text inputs.

## Verification

- Ajv successfully validated a populated case inserted into the compliant EN 1993 snapshot against the updated JSON Schema.
- Added a Rust text/pack equivalence and binary round-trip test with a populated case. The `repo test-file` invocation did not return during this slice, so its result is unconfirmed.
