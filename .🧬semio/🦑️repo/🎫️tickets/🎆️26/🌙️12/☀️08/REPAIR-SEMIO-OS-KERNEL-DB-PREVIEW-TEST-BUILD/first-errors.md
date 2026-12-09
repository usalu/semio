# 🩹 First Errors of `semio-os-kernel-db-preview` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T17:10:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔮️preview/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:15)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔮️preview/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:15:97
   |
15 |         diff: protocol::ArtifactDiff { schema: protocol::SchemaId("test".to_string()), payload: Vec::new() },
   |                                                                                                 ^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<_>`
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<_>`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔮️preview/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔮️preview/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:16:103
   |
16 |         inverse: protocol::InverseMutation { schema: protocol::SchemaId("test".to_string()), payload: Vec::new() },
   |                                                                                                       ^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<_>`
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<_>`
```
