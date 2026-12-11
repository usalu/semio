# 🩹 First Errors of `semio-os-kernel-db-storage-sqlite` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T01:03:56Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/📦️packages/🦀️rust/../../💽️sqlite-storage/🪶️sqlite-storage-backend/🦀️.rs:74)

```text
error[E0599]: no variant, associated function, or constant named `Sqlite` found for enum `db_io_registry::DbIoBackendKind` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/📦️packages/🦀️rust/../../💽️sqlite-storage/🪶️sqlite-storage-backend/🦀️.rs:74:81
   |
74 |         let control = register_db_io_backend_prepared_with_use(DbIoBackendKind::Sqlite, executor, pool.clone(), pool_use, rollback)?;
   |                                                                                 ^^^^^^ variant, associated function, or constant not found in `db_io_registry::DbIoBackendKind`
```
