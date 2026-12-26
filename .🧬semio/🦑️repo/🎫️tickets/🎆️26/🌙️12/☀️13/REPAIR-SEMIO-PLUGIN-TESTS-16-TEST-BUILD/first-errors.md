# 🩹 First Errors of `semio-plugin-tests-16` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-server at 2026-12-25T16:54:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:231)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:231:40
    |
231 |         for (token, bytes) in &receipt.witness_pages {
    |                                        ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:239)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:239:38
    |
239 |             let (_, bytes) = receipt.witness_pages.last().expect("subscribed action publishes a witness terminal");
    |                                      ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:245)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:245:34
    |
245 |         } else { assert!(receipt.witness_pages.is_empty()); }
    |                                  ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:282)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:282:29
    |
282 |         assert_eq!(!receipt.witness_pages.is_empty(), row["witnessPages"].as_bool().unwrap());
    |                             ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:284)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:284:32
    |
284 |             assert_eq!(receipt.witness_pages.len(), 1);
    |                                ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:285)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:285:43
    |
285 |             let (token, bytes) = &receipt.witness_pages[0];
    |                                           ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:300)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:300:34
    |
300 | ...   } else { assert!(receipt.witness_pages.is_empty()); assert!(!receipt.lanes.contains(&TypedOperationResultLane::CommitWitness)...
    |                                ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥝️tests-16/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/🦀️.rs:57)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥝️tests-16/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/🦀️.rs:57:9
   |
57 | ...   test_typed_operation_slot_release_on_every_outcome::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, mounted_policy, &...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^                                                                                                                                                                -------------- argument #4 of type `ViewModel` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs:346:13
help: provide the argument
   |
57 |         test_typed_operation_slot_release_on_every_outcome::<KeyedTestApp>(keyed_test_registry().await, "compositeEdit", |target, value| TestCommand::CompositeEdit { slot: String::new(), child_id: target.into(), child_value: value }, /* ViewModel */, mounted_policy, &mut identity).await;
   |                                                                                                                                                                                                                                           ++++++++++++++++
```
