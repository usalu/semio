# 🩹 First Errors of `semio-os-kernel-db-wal` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:25:18Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe -p semio-os-kernel-db-durability -p semio-os-kernel-db-wal -p semio-os-kernel-db-wal-log -p semio-os-kernel-db -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📝️wal/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🧰️wal-test-fixtures/🦀️.rs:68)

```text
error[E0599]: no method named `next` found for struct `WalReplayCursor<'storage, S>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📝️wal/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🧰️wal-test-fixtures/🦀️.rs:68:41
   |
68 |     while let Some(mut record) = replay.next().await.unwrap() {
   |                                         ^^^^ method not found in `WalReplayCursor<'_, impl WalStorage>`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📝️wal/📦️packages/🦀️rust/../../🧪️tests/🔬️retained/🦀️.rs:108)

```text
error[E0599]: no method named `next` found for struct `WalReplayCursor<'storage, S>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📝️wal/📦️packages/🦀️rust/../../🧪️tests/🔬️retained/🦀️.rs:108:29
    |
108 |     assert!(matches!(replay.next().await, Err(DbError::Unavailable(_))));
    |                             ^^^^ method not found in `WalReplayCursor<'_, MemoryStorage>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📝️wal/📦️packages/🦀️rust/../../🧪️tests/🔬️retained/🦀️.rs:253)

```text
error[E0599]: no method named `next` found for struct `WalReplayCursor<'storage, S>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📝️wal/📦️packages/🦀️rust/../../🧪️tests/🔬️retained/🦀️.rs:253:41
    |
253 |     while let Some(mut record) = replay.next().await.unwrap() {
    |                                         ^^^^ method not found in `WalReplayCursor<'_, WalRef<'_>>`
```
