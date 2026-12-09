# Replacing SQLite with in-house stores (rusqlite and libsqlite3-sys out of every non-dev dependency)

Work packages: WP1 generic event log (new framework module), WP2 os db storage backend on top of it, WP3 lease transaction crate (own report: `sqlite-replacement-leases.md`).

## Result

- `cargo tree --workspace -i libsqlite3-sys -e normal` no longer lists any workspace crate; `rusqlite` remains only as a dev-dependency test oracle in `semio-framework-event-log`, `semio-framework-process-lease-transaction` and `semio-framework-repo-cli`.
- Verification results are in the section "Verification" at the end.

## WP1 - `semio-framework-event-log` (reusable framework module)

Location: `🧰️framework/🔨️modules/📁️filesystem/📜️event-log`.

Design (schema-first, event-sourced, CQRS, no CRUD):
- Schema `🧬️schema/🔣️.json` holds the whole wire layout (magic, versions, header, frame head, event head, operation codes, CRC-32 polynomial and check value, limits). Rust reads its constants from the schema.
- One append-only file of checksummed frames. A frame (length, CRC-32, body) is one atomic commit of several events. Events: `set`, `add`, `cut`, `mark`, `remove` (and the internal `seal`). The index (ordered map of records with extents into the log) is a pure fold of the events and is rebuilt by replay; values stay in the file and are read by positional reads.
- Command side: `LogStore::commit(decide)` takes the exclusive whole-file lock (`std::fs::File::try_lock`, which is `flock` on unix and `LockFileEx` on Windows, via a stable sidecar `<log>.lock`), catches up with the frames other processes appended, lets the command decide on the latest state, appends the returned events as one frame with one positional write and `fdatasync`. Query side: `LogStore::view` catches up lock-free and reads the folded index.
- Crash safety: a torn or checksum-failed tail frame (ending at the file end) is ignored by readers and truncated by the next writer; damage in front of valid frames is `Corrupt`; a foreign file (for example an old SQLite file) is `Foreign`.
- Compaction (`compact`) = the snapshot: live records are rewritten into a fresh generation file (fsync), a `seal` frame is appended to the old generation so other processes know to re-adopt, the new file is renamed over the log atomically and the directory is fsynced. An abandoned compaction (seal without rename) is repaired by the next writer. `needs_compaction` is the garbage policy.
- Progress and cancellation: `Control { cancelled, progress }` is accepted by `open`, `view`, `commit` (lock wait), `compact`; replay and compaction report `Progress { phase, done, total }`.
- Errors are available in en and de (`LogError::message(Language)`); no default language.
- Memory mode (`open_memory`) for in-memory databases.

Tests (`🧪️tests`):
- `🔣️vectors.json`: language-agnostic vectors (CRC-32, headers, frames, three scenarios with expected query results).
- `🐍️.py`: independent oracle that regenerates the vectors with zlib's CRC-32 and `struct`; `python3 -I 🐍️.py` verifies the file.
- `🦀️.rs`: every scenario is replayed against file store, memory store and a SQLite oracle (rusqlite, dev-dependency only) and must give the vector's answer in all three; torn-tail recovery at every byte; mid-log damage and foreign file; two handles on one file seeing each other's commits and compaction; abandoned compaction repair; four concurrent writers with serial decisions; cancellation. 7 tests, all pass.

## WP2 - os db storage backend (crate `semio-os-kernel-db-storage-sqlite`, dir `🪶️sqlite`)

The backend keeps its public surface (`SqliteStorage`, `DbIoBackendKind::Sqlite`, the engine feature name `sqlite`, the lane names in TS scripts), but is now a log backend: one `LogStore` instead of a SQLite connection plus 16 WAL readers. Renaming the surface (type, crate, directory, lane names) is mechanical but crosses TS check scripts, fixtures and feature names; it was left out on purpose and is listed under "Follow-ups".

Mapping of the six SQL tables to record tables (keys are length-prefixed document plus big-endian number so ordered scans and `latest` are range lookups):
- WAL segments: `set` (create), `add` (append), `mark` (seal flag), `cut` (truncate), `remove`.
- Snapshot generations, index runs, payloads (keyed by hash bytes): `set` / `remove`.
- Catalog root: `set` with the epoch in `aux`; the CAS decides on the latest state inside the commit.
- Leases: `set` with epoch in `aux`, expiry plus holder in the value; acquire/renew/release decide inside the commit (atomic against other processes).
- The old `db_io_stage` temp table became an in-memory per-operation stage; staged reads load the record once and emit page by page.
- WAL writer fences (`.semio-wal-writer` sidecar locks) are unchanged.
- The old reader pool and `WalSync` checkpoint are gone: commits are durable on return, reads never write.
- Opening compacts a log whose dead bytes outweigh the live ones.

Changed: see the file list. Old on-disk SQLite database files at those paths are refused with `Foreign` and must be deleted; none exist in the repository.

## WP3 - lease transaction crate

See `sqlite-replacement-leases.md`. The TypeScript lease layer still uses system SQLite files as its cross-process lock, so the Rust crate now speaks SQLite's byte-range lock protocol and a pure-Rust subset of the file format; this keeps Rust and TS holders mutually exclusive.

## Files

Created (event log): everything under `🧰️framework/🔨️modules/📁️filesystem/📜️event-log/` (`🦀️.rs`, `🧬️schema/🔣️.json`, `🧾️frame/🦀️.rs`, `🗂️index/🦀️.rs`, `📼️backing/🦀️.rs`, `🧪️tests/🦀️.rs`, `🧪️tests/🔣️vectors.json`, `🧪️tests/🐍️.py`, `📦️packages/🦀️rust/Cargo.toml`).

Changed (backend), all below `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/`:
- `🪶️sqlite/📦️packages/🦀️rust/Cargo.toml` (rusqlite replaced by the event-log dependency)
- `🪶️sqlite/💽️sqlite-storage/🦀️.rs`, `🧬️schema-and-connection/🦀️.rs`, `🧰️sqlite-executor/🦀️.rs`, `📨️sqlite-task-executor/🦀️.rs`, `🪶️sqlite-storage-backend/🦀️.rs`
- `🪶️sqlite/🧪️tests/🔬️sqlite-storage-unit/🦀️.rs`
- `🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs` (line 194: oracle check without rusqlite)
- TS check markers: `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🎛️commands/✍️wal-checks/🟦️.ts`

Changed (workspace): `Cargo.toml` (member added), `Cargo.lock` (regenerated by cargo).

Lease crate files: see `sqlite-replacement-leases.md`.

Ticket folder: `sqlite-replacement.md`, `sqlite-replacement-leases.md`, `lease-ts-interop-check.mjs`, `sqlite-replacement-verify.sh`.

## Follow-ups and gaps

- Rename the backend surface (`SqliteStorage`, `DbIoBackendKind::Sqlite`, crate and directory `sqlite`, engine feature `sqlite`, TS lane names) to the log naming in one mechanical pass.
- The backend open (replay) and automatic compaction run inside an executor step that has no cancellation handle, so they use `Control::NONE`; `LogStore` itself supports progress and cancellation, a handle needs to be threaded through `BackendOpen`.
- The `semio-os-kernel-db-storage` lib tests, the `semio-os-kernel-db-cli` build and the `semio-os-kernel-db-engine` tests did not compile before this work; they are fixed and green, see "Verification".
- Windows lock code (lease crate) is type-checked only.
- bun is not installed on this host, so the TS lease suites were not run (a node 24 script covers interop).

## Rename and cancellation

Results: `cargo test -p semio-os-kernel-db-storage --lib` 19 passed, 2 ignored (dev-dependency fix verified); `cargo test -p semio-os-kernel-db-storage-log` 10 passed; `cargo check --tests` passes for `semio-os-kernel-db-storage-log`, `semio-os-kernel-db-engine` and `semio-os-kernel-db` (the db crate re-exports `storage_log`). Hub (`semio-hub-runtime`) and `semio-os-kernel-db-cli` checks are NOT verified. With 6.6 GiB free again, bare `cargo` is now refused by the compiler ingress ("requires the repository launcher"); the `mcp__repo__cargo` tool failed in about 50 ms with exit -1 and no output; and `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-os-kernel-db-cli -j2` reports that the installed repo is older than the checkout's Cargo contract and asks for `repo run repo-mcp:install`. I did not run that install because it replaces the user's installed `repo` binary. The hub change is two lines (`db::storage_log::LogStorage::open`, `DbBackend::Log`). My generated files under `🗑️generated/` were deleted.

Rename (SQLite names to log names, no aliases): `SqliteStorage` is `LogStorage`; `DbIoBackendKind::Sqlite`, `DbIoBackendControl::Sqlite`, `DbBackend::Sqlite` and the `WalRef`/`SnapshotRef`/`PayloadRef`/`CatalogRef`/`IndexRef`/`LeaseRef` variants are `Log`; crate `semio-os-kernel-db-storage-sqlite` is `semio-os-kernel-db-storage-log` (lib `db_storage_log`, id `os-db-storage-log`, project `@semio-tech/os-db-storage-log-rs`); `db::storage_sqlite` is `db::storage_log`; directory `🪶️sqlite` is `📜️log`; test names and lane names `sqlite` are `log`. The engine feature `sqlite` no longer exists in any Cargo.toml (only the dead `--features` plumbing of `reopen-storm-check` named it), so that plumbing was removed.

Deliberately kept: the hub selector `OS_HUB_STORAGE_BACKEND=sqlite` / `OS_HUB_DB_SQLITE` / `db.sqlite3` (shared with the real SQLite artifact chunk CAS arm, a different family), `SqliteDatabaseV1` oracles in TS checks, and the literal `SQLite format 3` bytes in the foreign-file test (a real foreign SQLite header).

Ordering note: the rename was applied before the `## Verification` marker of the coordinator's ordering was seen; the old paths were not recreated by other agents when checked.

Cancellation and progress: `OpenHandle` (cancel, cancelled, progress), `OpenProgress`, `OpenPhase` in the backend crate; `LogStorage::open_with(pool, path, handle)`; dropping the open future cancels the handle. The handle lives in `LogDbIoExecutor` (registered before the `BackendOpen` task runs), so the shared `DbIoTask::BackendOpen` and the other backends are untouched. Replay and the automatic compaction in `open_store` use it instead of `Control::NONE`. `view`/`commit` calls still use `Control::NONE` (short queries). New test: `a_cancelled_open_stops_the_replay_and_an_open_reports_its_progress`.

Dev-dependencies: `semio-framework-trace = { workspace = true }` added to `semio-os-kernel-db-storage` (`serde` was already present). Not verified: `cargo test -p semio-os-kernel-db-storage --lib` failed with "No space left on device" on the shared build disk, twice. `cargo test -p semio-os-kernel-db-storage-log`: 10 passed.

Base: `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db`.
- Removed (moved): `🗄️storage/🪶️sqlite` (whole tree), `⚙️engine/🧪️tests/🔬️unit/📬️original-media-sqlite`.
- Created (moved): `🗄️storage/📜️log` with `🦀️.rs`, `📦️packages/🦀️rust/{Cargo.toml,📋️project.json}`, `💽️log-storage/{🦀️.rs,🧬️schema-and-connection,🧰️log-executor,📨️log-task-executor,📜️log-storage-backend}/🦀️.rs`, `🧪️tests/🔬️log-storage-unit/{🦀️.rs,🔣️stage.json}`; `⚙️engine/🧪️tests/🔬️unit/📬️original-media-log/🦀️.rs`.
- Changed: `$base/🦀️.rs`, `$base/📦️packages/🦀️rust/Cargo.toml`, `$base/⚙️engine/📦️packages/🦀️rust/Cargo.toml`, `$base/⚙️engine/🧪️tests/⏱️throughput/🦀️.rs`, `$base/⚙️engine/🧪️tests/🔬️unit/🦀️.rs`, `$base/⚙️engine/🧪️tests/🔬️unit/🧭️long-module-and-source-laws/🦀️.rs`, `$base/🧪️tests/🧫️fixtures/📦️crate-boundaries/🔣️.json`; under `🗄️storage`: `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🧭️db-backend/🦀️.rs`, `📼️wal-and-snapshot-refs/🦀️.rs`, `🗂️payload-catalog-index-and-lease-refs/🦀️.rs`, `📇️io-registry/🎛️backend-registration-and-executor/🦀️.rs`, `📇️io-registry/🧱️platform-buffers/🦀️.rs`, `📇️io-registry/🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs`, `🧱️io-core/📨️tasks-results-and-census/🦀️.rs`, `🧱️io-core/🚦️executor-driver-and-faults/🦀️.rs`, `🚦️io-driver/🧪️tests/🔬️db-io-retained-fixtures/🔁️retry-driver-and-backend-controls/🦀️.rs`, `🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs`, `🧪️tests/🔬️fence-conformance/🦀️.rs`, `🧪️tests/🧫️fixtures/🔐️backend-pool-use/🔣️.json`, `🔐️writer/🧪️tests/🧫️fixtures/🌐️remote-guard/🔣️.json`, `🐘️postgres/🦀️.rs` (comment).
- Changed elsewhere: `Cargo.toml`, `🧰️framework/Cargo.toml`, `📋️build-owners.json`, `🔒️dependencies.json`, `Cargo.lock` (cargo), `🌎️hub/🏗️bootstrap/🛑️lifecycle/🦀️.rs`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🎛️commands/✍️wal-checks/🟦️.ts`, `.../🎛️commands/📄️document-checks/🟦️.ts`, the `🦑️repo/🔨️modules/📚️library` files `⚖️laws/🔬️interactivity-audit/{🗂️files/🟦️.ts,🗂️files/🧪️tests/🗂️files/🔣️.json,🗄️database/🟦️.ts,🗄️database/🧮️b1b6-p1q-r4/🟦️.ts,🗄️database/🧪️tests/🔬️interactivity-db-io/🟦️.ts,🗄️database/🧪️tests/🔬️interactivity-db-io-b1-b6/🟦️.ts}`, `🎛️commands/✅️verify/🔬️interactivity-lanes/🟦️.ts`, `🔍️discovery/📖️source-access/🟦️.ts`, `🧪️tests/🧫️fixtures/🧱️rust-source-direction/🔔️deferred-wake-ownership/🔣️.json`.

## Verification

Build recipe: `env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= nice -n 10 cargo <cmd> -j2` on the default lane (earlier runs used a private target dir, which was removed after the disk emergency).

Passing, with the last observed result:
- `cargo tree --workspace -i libsqlite3-sys -e normal`: "nothing to print", so no non-dev dependency pulls SQLite in.
- `semio-framework-event-log`: 7 tests passed; `semio-framework-process-lease-transaction`: 14 passed; `semio-os-kernel-db-storage-log`: 10 passed (the last two as recorded above).
- `cargo test -p semio-os-kernel-db-storage --lib`: 19 passed, 2 ignored (the postgres and neo4j fence laws, which need a claimed server).
- `cargo test -p semio-os-kernel-db-engine`: 46 passed, 2 ignored (claimed-server throughput laws).
- `cargo test -p semio-framework-repo-cache-custody` with `SEMIO_TEST_ARTIFACT_DIR` set: 5 passed.
- `cargo check -p semio-os-kernel-db-cli` and `cargo check -p semio-framework-repo-cli --target x86_64-unknown-linux-gnu`: pass.
- `cargo check -p semio-framework-repo-cli --target x86_64-pc-windows-gnu`: passed after adding `#![cfg_attr(windows, feature(windows_by_handle))]` to the fleet-status readers crate; the final re-run after the last storage and engine edits could not start because another agent was reorganising the repository root (root `Cargo.toml` and toolchain file briefly missing). Those last edits are in crates that `semio-framework-repo-cli` does not depend on.
- Smoke test of the installed `repo` binary: `repo leases status` and `repo cache status` run and report. This is the previously installed binary: a fresh `repo` build from this checkout was blocked first by other agents' unfinished crates and then by the full disk, and the launcher currently refuses bare cargo. It therefore does not exercise the new lease code and should be repeated after the launcher reinstall (`repo cargo ... -- build -p semio-framework-repo-cli --bin repo`).

Pre-existing failures fixed while verifying (not SQLite related):
- `semio-os-kernel-db-cli`: `encode_pathmap_json` now returns the paged `CausalPayload` every caller stores in an envelope (`🗿️artifact/🧬️contract/🗺️pathmap-diff-and-bridge/🦀️.rs`).
- `semio-os-kernel-db-storage` lib tests did not compile:
  - dev-dependencies `serde` and `semio-framework-trace-memory-testing` were added, and the duplicated `#[path]` copy of the allocation observer was replaced by the crate, so the observer shares the global allocator's state;
  - internals the tests need are now `pub` (`db_io_fault_custody_release`, `db_io_close_structured_fault`, `DB_IO_STRUCTURED_FAULT_CLOSE_GRANT`, `DbIoPageLease::used`, `DbIoOperationCreditSlot`, `DbIoOperationLedger`, `DB_IO_LOST_OWNER_CURSOR`, `db_io_allocate_task`) with the imports added in the unit test;
  - the four fault-custody laws that share process-global arenas run process-isolated;
  - the fence conformance children now re-execute under their real test names.
- Root cause of the `db_io_fault_prebirth_custody_...` failure (4096 bytes born when a fault is dropped): the first drop of a fault wakes the lost-owner maintenance, which locks all 64 `WAL_WRITER_CONTROLLERS` mutexes, and each mutex allocates 64 bytes on its first lock on this platform (64 x 64 = 4096). It is a one-time platform lazy initialisation, not a leak and not io-core drift. The law's invariant (a fault drop is allocation-free) holds once the table is touched, so the test now touches every controller mutex before it measures.
- `semio-os-kernel-db-engine` tests did not compile or pass:
  - the test hooks were gated on `cfg(test)` in crates that are dependencies when the engine tests build; they are now `cfg(any(test, feature = "testkit"))` in `engine-base`, `engine-handle`, `database-handle` and `database-open-and-mount`;
  - `DbBackend::Fault` and its ref variants are `testkit`-gated;
  - the engine got a `testkit` feature and a self dev-dependency so both build modes agree;
  - `FsStorage::writer_admission_census`, `ArtifactHistoryAdmissionSlot` and `ArtifactHistoryAdmissionState` are public;
  - fixtures use the current id and payload types (`SharedUtf8` actor ids, `CausalPayload` payloads, empty envelopes without paged payloads so the declared maximal batch fits its byte credit);
  - the media-log test closes its backend before shutting the pool down; the source-law test reads the module that holds the hello code.
- Throughput laws are wall-clock ratios: three of the first runs failed under a host load average of about 14 and passed on three direct reruns and the final suite run.

Changed files of this verification round (besides the ones listed above): `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️.rs`, the db files named in the bullets above under `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/` (`🗄️storage/🦀️.rs`, `🗄️storage/📦️packages/🦀️rust/Cargo.toml`, `🗄️storage/🧭️db-backend`, `🗄️storage/📼️wal-and-snapshot-refs`, `🗄️storage/🗂️payload-catalog-index-and-lease-refs`, `🗄️storage/🧱️io-core/{🚦️executor-driver-and-faults,📃️page-arena-and-lease,💳️credit-limits-and-operation-ledger}`, `🗄️storage/📇️io-registry/{🦀️.rs,🧹️task-faults-and-close}`, `🗄️storage/🚦️io-driver/{🦀️.rs,🏃️task-allocation-and-async-driver}`, `🗄️storage/📁️fs/💽️fs-storage/📁️fs-storage-backend`, `🗄️storage/🧪️tests/{🔬️unit,🔬️fence-conformance}`, `⚙️engine/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml,🧱️catalog-codec,🎫️handle,🧷️database-handle,🔓️database-open-and-mount,🧪️tests}`, `🗿️artifact/🧬️contract/🗺️pathmap-diff-and-bridge`).
