# 🩹 First Errors of `semio-os-kernel-db-fault-testing` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:32:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:717)

```text
error[E0599]: no method named `list_segments` found for enum `WalRef<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:717:56
    |
717 |     let segments_before = db_actor::block_on(wal_facet.list_segments(&core_document)).expect("list_segments");
    |                                                        ^^^^^^^^^^^^^ method not found in `WalRef<'_>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:61:14
    |
 61 |     async fn list_segments(&self, document: &ArtifactId) -> Result<DbIoU64List, DbError>;
    |              ------------- the method is available for `WalRef<'_>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `WalStorage` which provides `list_segments` is implemented but not in scope; perhaps you want to import it
    |
 31 + use db_io_core::WalStorage;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:718)

```text
error[E0599]: no method named `segment_len` found for enum `WalRef<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:718:101
    |
718 | ...map(|&index| db_actor::block_on(wal_facet.segment_len(&core_document, index)).expect("segment_len")).collect();
    |                                              ^^^^^^^^^^^ method not found in `WalRef<'_>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:54:14
    |
 54 |     async fn segment_len(&self, document: &ArtifactId, index: u64) -> Result<u64, DbError>;
    |              ----------- the method is available for `WalRef<'_>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `WalStorage` which provides `segment_len` is implemented but not in scope; perhaps you want to import it
    |
 31 + use db_io_core::WalStorage;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:724)

```text
error[E0599]: no method named `list_segments` found for enum `WalRef<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:724:55
    |
724 |     let segments_after = db_actor::block_on(wal_facet.list_segments(&core_document)).expect("list_segments");
    |                                                       ^^^^^^^^^^^^^ method not found in `WalRef<'_>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:61:14
    |
 61 |     async fn list_segments(&self, document: &ArtifactId) -> Result<DbIoU64List, DbError>;
    |              ------------- the method is available for `WalRef<'_>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `WalStorage` which provides `list_segments` is implemented but not in scope; perhaps you want to import it
    |
 31 + use db_io_core::WalStorage;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:725)

```text
error[E0599]: no method named `segment_len` found for enum `WalRef<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🦀️.rs:725:99
    |
725 | ...map(|&index| db_actor::block_on(wal_facet.segment_len(&core_document, index)).expect("segment_len")).collect();
    |                                              ^^^^^^^^^^^ method not found in `WalRef<'_>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:54:14
    |
 54 |     async fn segment_len(&self, document: &ArtifactId, index: u64) -> Result<u64, DbError>;
    |              ----------- the method is available for `WalRef<'_>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `WalStorage` which provides `segment_len` is implemented but not in scope; perhaps you want to import it
    |
 31 + use db_io_core::WalStorage;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:53)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:53:65
   |
53 |         let decoded = db_artifact_contract::decode_pathmap_json(&envelope.diff.payload).await.unwrap();
   |                       ----------------------------------------- ^^^^^^^^^^^^^^^^^^^^^^ expected `&[u8]`, found `&PagedBytes<9223372036854775807>`
   |                       |
   |                       arguments to this function are incorrect
   |
   = note: expected reference `&[u8]`
              found reference `&PagedBytes<9223372036854775807>`
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract/📦️packages/🦀️rust/../../🗺️pathmap-diff-and-bridge/🦀️.rs:50:14
   |
50 | pub async fn decode_pathmap_json(bytes: &[u8]) -> Result<serde_json::Value, DbError> {
   |              ^^^^^^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:215)

```text
error[E0599]: no method named `acquire_writer` found for struct `MemoryStorage` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:215:49
    |
215 |         let writer = db_actor::block_on(storage.acquire_writer(&document)).map_err(|err| err.to_string())?;
    |                                                 ^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:30:14
    |
 30 |     async fn acquire_writer(&self, document: &ArtifactId) -> Result<WalWriterPermit, DbError>;
    |              -------------- the method is available for `MemoryStorage` here
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `acquire` with a similar name, but with different arguments
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:182:5
    |
182 |     async fn acquire(&self, resource: &str, holder: &str, ttl_ms: u64, now_ms: u64) -> Result<EpochFence, DbError>;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `WalStorage` which provides `acquire_writer` is implemented but not in scope; perhaps you want to import it
    |
205 +     use db_io_core::WalStorage;
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:217)

```text
error[E0599]: no method named `create_segment` found for struct `MemoryStorage` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:217:21
    |
217 |             storage.create_segment(&writer, 0).await?;
    |                     ^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:33:14
    |
 33 |     async fn create_segment(&self, writer: &WalWriterPermit, index: u64) -> Result<(), DbError>;
    |              -------------- the method is available for `MemoryStorage` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `WalStorage` which provides `create_segment` is implemented but not in scope; perhaps you want to import it
    |
205 +     use db_io_core::WalStorage;
    |
help: there is a method `delete_segment` with a similar name
    |
217 -             storage.create_segment(&writer, 0).await?;
217 +             storage.delete_segment(&writer, 0).await?;
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:218)

```text
error[E0599]: no method named `append` found for struct `MemoryStorage` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🧪️tests/🧯️fault-storage/📦️packages/🦀️rust/../../🧪️tests/🧯️fault-storage-laws/🦀️.rs:218:21
    |
218 |             storage.append(&writer, 0, pages(bytes)).await?;
    |                     ^^^^^^ method not found in `MemoryStorage`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🧱️io-core/📦️packages/🦀️rust/../../🗃️storage-capabilities-and-traits/🦀️.rs:37:14
    |
 37 |     async fn append(&self, writer: &WalWriterPermit, index: u64, bytes: DbIoPages) -> Result<u64, DbError>;
    |              ------ the method is available for `MemoryStorage` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `WalStorage` which provides `append` is implemented but not in scope; perhaps you want to import it
    |
205 +     use db_io_core::WalStorage;
    |
```
