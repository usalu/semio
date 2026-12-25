# 🩹 First Errors of `semio-plugin-tests-16` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T11:01:48Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:202)

```text
error[E0603]: enum `TypedOperationResultLane` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:202:27
    |
202 |     use semio_plugin_job::TypedOperationResultLane;
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^ private enum
    |
note: the enum `TypedOperationResultLane` is defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs:34:4
help: import `TypedOperationResultLane` directly
    |
202 -     use semio_plugin_job::TypedOperationResultLane;
202 +     use semio_framework_actor::component::typed_operation_page::TypedOperationResultLane;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:259)

```text
error[E0603]: enum `TypedOperationResultLane` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:259:27
    |
259 |     use semio_plugin_job::TypedOperationResultLane;
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^ private enum
    |
note: the enum `TypedOperationResultLane` is defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs:34:4
help: import `TypedOperationResultLane` directly
    |
259 -     use semio_plugin_job::TypedOperationResultLane;
259 +     use semio_framework_actor::component::typed_operation_page::TypedOperationResultLane;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:105)

```text
error[E0593]: closure is expected to take 1 argument, but it takes 5 arguments
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:105:64
    |
105 |           let (mutations, inverse_group, operation,mut caller) = semio_plugin_tests_02::publication_mounted_test_hosts::publication_mounted_unit_2::test_mounted_original_owned_publication(&mut app, emit, meta(), row["parentTouched"].as_bool().unwrap(), |app, emit, operation, caller, decoder| {
    |                                                                  ^                                                                                                                                                                                           --------------------------------------- takes 5 arguments
    |  ________________________________________________________________|
    | |
106 | |             use semio_plugin_tests_mounted_fixtures::plugin_runtime_plugin_builder_contract_support_1::{CompositeEditLadder, CompositeEditTarget};
107 | |             use semio_plugin_decl_views::AppOperationContext;
108 | |             let policy = artifact_app_laws::fixture_mounted_policy();
...   |
138 | |             child.snapshot_ref().count != 0
139 | |         }).collect()).await;
    | |_____________________^ expected closure that takes 1 argument
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:105)

```text
error[E0061]: this function takes 5 arguments but 6 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:105:64
    |
105 |           let (mutations, inverse_group, operation,mut caller) = semio_plugin_tests_02::publication_mounted_test_hosts::publication_mounted_unit_2::test_mounted_original_owned_publication(&m...
    |                                                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
136 |           }, |app| (0..count).map(|index| {
    |  ____________-
137 | |             let TestMembers::Child(child) = &app.child_composition.children.get(&("slot".into(), format!("child-{}", index + 1))).unwrap().member;
138 | |             child.snapshot_ref().count != 0
139 | |         }).collect()).await;
    | |____________________- unexpected argument #6
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍐️tests-02/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/🏇️publication-mounted/../../../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs:3:13
help: remove the extra argument
    |
136 -         }, |app| (0..count).map(|index| {
137 -             let TestMembers::Child(child) = &app.child_composition.children.get(&("slot".into(), format!("child-{}", index + 1))).unwrap().member;
138 -             child.snapshot_ref().count != 0
139 -         }).collect()).await;
136 +         }).await;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:221)

```text
error[E0433]: cannot find module or crate `semio_plugin_testing_instance_laws` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:221:33
    |
221 | ...= Some(semio_plugin_testing_instance_laws::dispatch_addressed_fixture_with_witness_on_original(&mut app, &address, &mut args, &m...
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_testing_instance_laws`
    |
help: there is a crate or module with a similar name
    |
221 -         let mut admitted = Some(semio_plugin_testing_instance_laws::dispatch_addressed_fixture_with_witness_on_original(&mut app, &address, &mut args, &mut fault, Some("edit"), demand, &meta(), &mut identity, cx).await.expect("the addressed mutation is admitted under its original Source"));
221 +         let mut admitted = Some(semio_plugin_testing_laws::dispatch_addressed_fixture_with_witness_on_original(&mut app, &address, &mut args, &mut fault, Some("edit"), demand, &meta(), &mut identity, cx).await.expect("the addressed mutation is admitted under its original Source"));
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:230)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:230:40
    |
230 |         for (token, bytes) in &receipt.witness_pages {
    |                                        ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:238)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:238:38
    |
238 |             let (_, bytes) = receipt.witness_pages.last().expect("subscribed action publishes a witness terminal");
    |                                      ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:244)

```text
error[E0609]: no field `witness_pages` on type `TypedOperationFixtureReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/🦀️.rs:244:34
    |
244 |         } else { assert!(receipt.witness_pages.is_empty()); }
    |                                  ^^^^^^^^^^^^^ unknown field
    |
    = note: available fields are: `downloads`, `ownership_receipts`, `lanes`, `effects`, `events` ... and 9 others
```
