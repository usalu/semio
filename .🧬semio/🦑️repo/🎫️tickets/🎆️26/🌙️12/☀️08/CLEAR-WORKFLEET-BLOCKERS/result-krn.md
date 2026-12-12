# KRN result (12/11 Midday): semio-os-kernel, 8 db sub-crates, semio-os-mcp

## Done
- `semio-os-kernel`: the health row (unexpected closing delimiter, 12/08) is stale; `check -p semio-os-kernel --tests` is green at the current tree, no edit.
- `db-artifact-history`, `db-preview`, `db-sync-laws`: green at the current tree, no edit.
- `db-io-driver`, `db-storage-memory`: tests used `serde::Deserialize` derives without the dev-dependency; added `serde = { workspace = true }` to both `📦️packages/🦀️rust/Cargo.toml`. `db-storage-memory` tests also polled futures without `Future` in scope (edition 2021): added `use std::future::Future as _;` to `🗃️memory/🧪️tests/🔬️unit/🦀️.rs` and `🔬️db-io-retained-fixtures/🦀️.rs`.
- `db-io-driver`: tests reached the private `DbIoRejectedBackendRegistry` (io-registry) and `WalWriterEntry` (io-driver wal-writer-table); both made `pub`, the registry also re-exported from io-registry `🦀️.rs`.
- `db-snapshot`: `SubSource: PackSource` lacked `type Error`; added `type Error = pack::PackRefusal;` in `📸️snapshot/🧵️snapshot-segment-io/🦀️.rs` (the `read_chunk` on `!` error was a cascade).
- `db-storage-sqlite`: `DbIoBackendKind::Sqlite` no longer exists (kinds are Memory, Filesystem, Log, Postgres, Neo4j); the backend runs a `LogDbIoExecutor`, so it registers as `DbIoBackendKind::Log`.
- `db-sync`: its lib includes the trace-memory-testing source via `#[path]`, which needs `semio-framework-trace` and `serde_json`; added both as dev-dependencies.
- `semio-os-mcp`: half-landed artifact-id grammar feature (consumers, tests, fixture, AJV oracle and committed mirror existed, definitions did not). Added `ARTIFACT_ID_PATTERN`, `ARTIFACT_ID_MAX_LENGTH`, `artifact_id_shape()`, `is_artifact_id()`, `invalid_artifact_id()` to `🧬️schema/📄️artifact-tool-schemas/🦀️.rs`, and used `artifact_id_shape()` for the artifactId property of the open/create/validate/snapshot/export input shapes (grammar = the fixture pattern, matches the committed mirror). Also added dev-dependency `semio-framework-diagnostic` to `semio-os-mcp` Cargo.toml (the original E0433).

## Verified by
`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p <crate> --tests`, one at a time, foreground: exit 0 for semio-os-kernel, db-artifact-history, db-preview, db-sync-laws (unchanged tree), and after the edits for db-snapshot, db-storage-memory, db-storage-sqlite, db-sync, db-io-driver.

## Not done
- `semio-os-mcp --tests` still exits 101, now only in `semio-plugin-runtime-ops` (not mine): `🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/{🦀️.rs,metadata.rs,window-view.rs}` (edited 15:01 by a peer) use `semio_framework_hash` without a manifest dependency, `SurfaceContexts::take_view_cache/put_view_cache` and `ViewModel::is_bound_to`, which do not exist yet. The mcp schema and diagnostic errors are gone; the artifact-id schema tests (`semio-os-mcp-schema`) were not run, only compiled as a dependency. Re-check mcp once the plugin lane finishes that edit.
- The artifact-id mirror/fixture test and the AJV oracle (`bun test`) were not run.
