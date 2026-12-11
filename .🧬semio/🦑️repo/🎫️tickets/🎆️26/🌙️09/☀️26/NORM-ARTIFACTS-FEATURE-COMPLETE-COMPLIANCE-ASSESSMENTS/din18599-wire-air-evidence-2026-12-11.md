# DIN 18599 air-evidence wire type

The DIN snapshot JSON schema permits omitted air-treatment evidence, while the TypeScript parser normalizes omission to `null` and the Rust owned snapshot holds an `Option`. The TypeScript snapshot and artifact output interfaces now require the nullable property, accurately describing the owned result without changing accepted input. The SQLite test uses `satisfies` for the bridge-evidence and mutation literal types and covers omitted evidence, independent Ajv validation, wire normalization, and SQLite round-trip.

Targeted strict TypeScript checking passed for the snapshot/archive test and artifact twin. The complete DIN 18599 SQLite suite passed 46 tests with 1,334 assertions. No Cargo build was started.
