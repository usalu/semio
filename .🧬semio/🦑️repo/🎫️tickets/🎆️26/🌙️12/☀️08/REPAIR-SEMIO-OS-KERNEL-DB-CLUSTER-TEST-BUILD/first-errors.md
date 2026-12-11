# 🩹 First Errors of `semio-os-kernel-db-cluster` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:25:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe -p semio-os-kernel-db-durability -p semio-os-kernel-db-wal -p semio-os-kernel-db-wal-log -p semio-os-kernel-db -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🌐️cluster/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:173)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🌐️cluster/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:173:100
    |
173 |         diff: protocol::ArtifactDiff { schema: protocol::SchemaId("diff.v1".to_string()), payload: seq.to_le_bytes().to_vec() },
    |                                                                                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<u8>`
    |
    = note: expected struct `PagedBytes<9223372036854775807>`
               found struct `Vec<u8>`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🌐️cluster/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:174)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🌐️cluster/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:174:106
    |
174 |         inverse: protocol::InverseMutation { schema: protocol::SchemaId("diff.v1".to_string()), payload: Vec::new() },
    |                                                                                                          ^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<_>`
    |
    = note: expected struct `PagedBytes<9223372036854775807>`
               found struct `Vec<_>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🌐️cluster/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:277)

```text
error[E0433]: cannot find module or crate `semio_framework_hash` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🌐️cluster/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:277:36
    |
277 |             assert_eq!(pack_hash, *semio_framework_hash::hash(&expected).as_bytes());
    |                                    ^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_hash`
    |
help: there is a crate or module with a similar name
    |
277 -             assert_eq!(pack_hash, *semio_framework_hash::hash(&expected).as_bytes());
277 +             assert_eq!(pack_hash, *semio_framework_async::hash(&expected).as_bytes());
    |
```
