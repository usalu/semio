# Manifest generation scope

`🧰️framework/🔨️modules/🧬️schema/📽️projection/🧾️rows-a-h/🦀️.rs:623` is the authored CommandDefinition metadata. It presently lacks HostIngress; rendering alone cannot infer the Rust field. Add the owned metadata and matching enum row first. The isolated package is `semio-framework-schema-projection` (`📽️projection/📦️packages/🦀️rust/Cargo.toml`); `📽️projection/🧪️tests/🦀️.rs:3` validates metadata and writes its exact render to `SEMIO_TYPEGEN_OUT` when set. A managed scoped Cargo test of `typegen_tests::exports_typescript_bindings` can write to a ticket generated path for review, subject to normal admission. The checked-in generated TS should come from this tested output, not a guessed manual patch. No fresh artifact or successful scoped run was established.

The full generation run `20261229T165415521Z-61889-8d07n3` failed before compilation at recent profile guard after a long planning snapshot; no cache was changed.
