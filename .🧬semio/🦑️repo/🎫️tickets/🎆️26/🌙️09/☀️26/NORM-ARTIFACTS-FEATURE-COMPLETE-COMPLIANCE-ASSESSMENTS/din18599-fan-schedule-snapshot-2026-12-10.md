# DIN 18599 Fan Schedule Snapshot Contract

The thermal zone now carries the optional `fanSchedule` with the three explicit 2018 schedule identifiers from the usage-hours evidence. Null represents the existing generic indication. The Rust snapshot enum and nullable field are reflected in the snapshot and root JSON schemas, TypeScript reader, GraphQL and Proto declarations. Existing zone snapshots and five DSL examples explicitly represent the absent schedule. Text and binary tests exercise each selected schedule.

The full fixture exposed a missing monthly PV evidence declaration and missing Rust snapshot model, while other modules already consume that model. The snapshot model and JSON, TypeScript, GraphQL and Proto facets now include the three PV inputs and optional evidence. PV event and storage work remains separately owned.

Both `repo test-file` for the text and binary snapshot suites and `repo test-rust` for the targeted new tests stalled for several minutes without starting a compiler or yielding output; each was canceled. The Rust round trips remain unverified. Independent JSON-schema validation is being performed separately.

The coordinating agent reports that the live six-file cross-audit and all eight full snapshot/SQLite schema cases passed, and PV events were reconciled. This does not substitute for the stalled Rust round-trip tests.
