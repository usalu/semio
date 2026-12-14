# 🩹 First Errors of `semio-os-kernel-db-engine-catalog-create` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:23:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:561)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:561:17
    |
561 |     let close = rejected.close.clone();
    |                 ^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:562)

```text
error: type `DatabaseCreateCatalogRejectedOwner` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:562:16
    |
562 | ...q!(close.owner.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().and_then(|owner| owner.storage.as_ref()).map(|...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:565)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:565:18
    |
565 |     while !close.terminal_is_empty() {
    |                  ^^^^^^^^^^^^^^^^^ private type
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:568)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:568:19
    |
568 |     assert!(close.terminal_is_empty());
    |                   ^^^^^^^^^^^^^^^^^ private type
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:569)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:569:16
    |
569 |     assert_eq!(close.spent_submission_attempts.load(std::sync::atomic::Ordering::Acquire), usize::from(DATABASE_CREATE_CATALOG_RETR...
    |                ^^^^^ private type
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:570)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:570:13
    |
570 |     assert!(close.callback_worker_thread.load(std::sync::atomic::Ordering::Acquire));
    |             ^^^^^ private type
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:571)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:571:16
    |
571 |     assert_eq!(close.terminal_job_retirements.load(std::sync::atomic::Ordering::Acquire), 1);
    |                ^^^^^ private type
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:661)

```text
error: type `DatabaseCreateCatalogRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🏗️catalog-create/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:661:17
    |
661 |     let close = rejected.close.clone();
    |                 ^^^^^^^^^^^^^^^^^^^^^^ private type
```
