# 🩹 First Errors of `semio-os-kernel-db-sync-laws` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T17:10:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:218)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:218:100
    |
218 |         diff: protocol::ArtifactDiff { schema: protocol::SchemaId("diff.v1".to_string()), payload: seq.to_le_bytes().to_vec() },
    |                                                                                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<u8>`
    |
    = note: expected struct `PagedBytes<9223372036854775807>`
               found struct `Vec<u8>`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:219)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:219:106
    |
219 |         inverse: protocol::InverseMutation { schema: protocol::SchemaId("diff.v1".to_string()), payload: Vec::new() },
    |                                                                                                          ^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<_>`
    |
    = note: expected struct `PagedBytes<9223372036854775807>`
               found struct `Vec<_>`
```

## Error 3 (/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/macros.rs:48)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:30:26
   |
30 |     pages.diff.payload = vec![0x4d; db_io_core::DB_IO_PAGE_BYTES + 17];
   |     ------------------   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<{integer}>`
   |     |
   |     expected due to the type of this binding
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<{integer}>`
```

## Error 4 (/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/macros.rs:48)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:31:29
   |
31 |     pages.inverse.payload = vec![0x2a; db_io_core::DB_IO_PAGE_BYTES + 1];
   |     ---------------------   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<{integer}>`
   |     |
   |     expected due to the type of this binding
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<{integer}>`
```

## Error 5 (/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/macros.rs:48)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🔁️wal-command-decoder-and-replay-laws/🦀️.rs:37:28
   |
37 |     maximum.diff.payload = vec![0x6d; (db_io_core::DB_IO_OPERATION_PAGES - 1) * db_io_core::DB_IO_PAGE_BYTES];
   |     --------------------   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<{integer}>`
   |     |
   |     expected due to the type of this binding
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<{integer}>`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🪢️retained-sync-hello-laws/🦀️.rs:464)

```text
error[E0425]: cannot find function `database_sync_hello_retire_shared_text` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🪢️retained-sync-hello-laws/🦀️.rs:464:83
    |
464 |         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_retire_shared_text(&mut actor));
    |                                                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../🧱️hello-state/🦀️.rs:106:1
    |
106 | pub fn database_sync_hello_live_states() -> usize {
    | ------------------------------------------------- similarly named function `database_sync_hello_live_states` defined here
    |
help: a function with a similar name exists
    |
464 -         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_retire_shared_text(&mut actor));
464 +         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_live_states(&mut actor));
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🪢️retained-sync-hello-laws/🦀️.rs:471)

```text
error[E0425]: cannot find function `database_sync_hello_retire_shared_text` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🪢️retained-sync-hello-laws/🦀️.rs:471:83
    |
471 |         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_retire_shared_text(&mut last));
    |                                                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../🧱️hello-state/🦀️.rs:106:1
    |
106 | pub fn database_sync_hello_live_states() -> usize {
    | ------------------------------------------------- similarly named function `database_sync_hello_live_states` defined here
    |
help: a function with a similar name exists
    |
471 -         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_retire_shared_text(&mut last));
471 +         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_live_states(&mut last));
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🪢️retained-sync-hello-laws/🦀️.rs:476)

```text
error[E0425]: cannot find function `database_sync_hello_retire_shared_text` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️unit/🪢️retained-sync-hello-laws/🦀️.rs:476:83
    |
476 |         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_retire_shared_text(&mut last));
    |                                                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../🧱️hello-state/🦀️.rs:106:1
    |
106 | pub fn database_sync_hello_live_states() -> usize {
    | ------------------------------------------------- similarly named function `database_sync_hello_live_states` defined here
    |
help: a function with a similar name exists
    |
476 -         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_retire_shared_text(&mut last));
476 +         let (closed, born, released) = crate::test_allocation::observe_backing(|| database_sync_hello_live_states(&mut last));
    |
```
