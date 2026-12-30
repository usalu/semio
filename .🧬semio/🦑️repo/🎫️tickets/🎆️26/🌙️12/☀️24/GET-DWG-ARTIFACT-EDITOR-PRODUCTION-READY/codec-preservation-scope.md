# 🧾 Typed proxy graphic preservation scope

Typed graphics require a byte field in the schema-first common entity model, JSON, GraphQL, protobuf and TypeScript definitions, SQLite projection/reconstruction, Rust construction sites, import and all writer paths. Opaque entities already store separate graphics, so duplication or an explicit transfer policy must be resolved. Edits to geometry also need to invalidate or regenerate graphics; blindly preserving the original bytes risks retaining stale graphics. Foreign DWG versions require a version compatibility rule.

The present loss guard retains typed geometry, emits a precise missing-content notice and requires explicit loss acknowledgement before encoding. It is not full proxy graphic preservation. The test invocation from the preceding pass was interrupted when the worker turn ended; neither new regression has a test result. Avoid a cross-schema expansion until the affected suites and representation parity checks can run.

A second risk observed in source: the older LEADER reader consumes two legacy box dimensions without preserving them, while the AC1024 writer cannot represent them. A safe correction requires establishing whether these fields carry semantic content after version conversion, an independently generated old-version fixture, and a missing-content notice or an appropriate model; the field meanings and test evidence are not established in this pass.

## Binary reader slice

Extracted `read_entity_graphic`, which reads the version-specific graphic length and bounds allocation against the remaining record bits, and reused it for opaque entity preservation. The existing neutral graphic fixture now asserts that graphic bytes survive native opaque framing and independent re-reading for MTEXT and BLOCK. The acadrust reader also checks the generated files. The focused `repo test-rust` request is queued; no build or test result is available. Typed snapshot preservation and invalidation on geometry edits are still outstanding.
