# 🩹 First Errors of `semio-os-kernel-db-engine-catalog-bootstrap` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:23:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:165)

```text
error: type `DatabaseCatalogBootstrapRejectedCloseOwner` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:165:21
    |
165 |         let owner = rejected.close.owner.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:166)

```text
error: type `DatabaseCatalogBootstrapRejectedCloseOwner` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:166:32
    |
166 |         assert_eq!(Arc::as_ptr(owner.as_ref().unwrap().storage.as_ref().unwrap()) as usize, storage_pointer);
    |                                ^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:167)

```text
error: type `DatabaseCatalogBootstrapRejectedCloseOwner` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:167:20
    |
167 |         assert_eq!(owner.as_ref().unwrap().pages.as_ref().unwrap().operation(), operation);
    |                    ^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:168)

```text
error: type `DatabaseCatalogBootstrapRejectedCloseOwner` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:168:20
    |
168 |         assert_eq!(owner.as_ref().unwrap().pages.as_ref().unwrap().page_count(), DATABASE_CATALOG_BOOTSTRAP_PAGES + 1);
    |                    ^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:171)

```text
error: type `DatabaseCatalogBootstrapRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:171:26
    |
171 |     let (error, close) = rejected.mount_close_and_take_error();
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:173)

```text
error: type `DatabaseCatalogBootstrapRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:173:17
    |
173 |     let close = close.unwrap();
    |                 ^^^^^^^^^^^^^^ private type
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:174)

```text
error: type `DatabaseCatalogBootstrapRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:174:5
    |
174 |     wait_while("!close.terminal_is_empty()", || !close.terminal_is_empty());
    |     ^^^^^^^^^^ private type
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:174)

```text
error: type `DatabaseCatalogBootstrapRejectedClose` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🥾️catalog-bootstrap/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:174:46
    |
174 |     wait_while("!close.terminal_is_empty()", || !close.terminal_is_empty());
    |                                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```
