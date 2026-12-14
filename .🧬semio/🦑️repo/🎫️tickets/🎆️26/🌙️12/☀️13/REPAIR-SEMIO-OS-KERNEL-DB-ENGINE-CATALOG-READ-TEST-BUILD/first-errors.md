# 🩹 First Errors of `semio-os-kernel-db-engine-catalog-read` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:23:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:570)

```text
error: type `DatabaseCatalogReadRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:570:26
    |
570 |     let (error, close) = rejected.mount_close_and_take_error(test_worker_pool(), false);
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:574)

```text
error: type `DatabaseCatalogReadRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:574:6
    |
574 |     *close.controlled_submit_hook.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::new(move |job| queue_hook.l...
    |      ^^^^^ private type
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:575)

```text
error: type `DatabaseCatalogReadRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:575:11
    |
575 |     close.schedule();
    |           ^^^^^^^^ private type
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:582)

```text
error: type `DatabaseCatalogReadRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:582:21
    |
582 |         let owner = close.owner.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    |                     ^^^^^ private type
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:587)

```text
error: type `DatabaseCatalogReadRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:587:20
    |
587 |     assert!(!close.terminal_is_empty());
    |                    ^^^^^^^^^^^^^^^^^ private type
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:592)

```text
error: type `DatabaseCatalogReadRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:592:19
    |
592 |     assert!(close.terminal_is_empty(), "second mounted close grant releases the exact key and reaches terminal empty");
    |                   ^^^^^^^^^^^^^^^^^ private type
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:616)

```text
error: type `DatabaseCatalogReadAdmissionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:616:13
    |
616 |             DATABASE_CATALOG_READ_ADMISSION.lock().unwrap().slots[state.slot].generation = generation.checked_add(1).unwrap();
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:623)

```text
error: type `DatabaseCatalogReadAdmissionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/📖️catalog-read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:623:13
    |
623 |             DATABASE_CATALOG_READ_ADMISSION.lock().unwrap().slots[state.slot].generation = generation;
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```
