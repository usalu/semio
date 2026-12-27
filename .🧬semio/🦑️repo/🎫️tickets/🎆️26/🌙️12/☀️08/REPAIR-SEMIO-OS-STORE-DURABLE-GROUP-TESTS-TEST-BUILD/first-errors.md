# 🩹 First Errors of `semio-os-store-durable-group-tests` (tests)

Workspace `Cargo.toml`, revision `tree-20261224T0000`, checked on g1-m10 at 2026-12-24T05:19:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-durable-group-wire -p semio-os-store-durable-group -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:98)

```text
error[E0433]: cannot find module or crate `semio_os_store_space_schema` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:98:28
   |
98 | ...   store.dispatch(semio_os_store_space_schema::ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transact...
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_space_schema`
   |
help: there is a crate or module with a similar name
   |
98 -             store.dispatch(semio_os_store_space_schema::ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }, &mut identity).await.expect("an edit");
98 +             store.dispatch(semio_os_store_space_member::ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }, &mut identity).await.expect("an edit");
   |
help: consider importing one of these enums
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🦀️.rs:1:1
   |
 1 + use crate::ArtifactCommand;
   |
 1 + use semio_os_store_testing_prelude::ArtifactCommand;
   |
help: if you import `ArtifactCommand`, refer to it directly
   |
98 -             store.dispatch(semio_os_store_space_schema::ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }, &mut identity).await.expect("an edit");
98 +             store.dispatch(ArtifactCommand::Apply { mutations: vec![DemoMutation::SetN(SetN { n })], transaction: None }, &mut identity).await.expect("an edit");
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:99)

```text
error[E0433]: cannot find module or crate `semio_os_store_space_schema` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:99:28
   |
99 | ...   store.dispatch(semio_os_store_space_schema::ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut ide...
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_space_schema`
   |
help: there is a crate or module with a similar name
   |
99 -             store.dispatch(semio_os_store_space_schema::ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut identity).await.expect("a checkpoint");
99 +             store.dispatch(semio_os_store_space_member::ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut identity).await.expect("a checkpoint");
   |
help: consider importing one of these enums
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🦀️.rs:1:1
   |
 1 + use crate::ArtifactCommand;
   |
 1 + use semio_os_store_testing_prelude::ArtifactCommand;
   |
help: if you import `ArtifactCommand`, refer to it directly
   |
99 -             store.dispatch(semio_os_store_space_schema::ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut identity).await.expect("a checkpoint");
99 +             store.dispatch(ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }, &mut identity).await.expect("a checkpoint");
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:102)

```text
error[E0433]: cannot find module or crate `semio_os_store_space_schema` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:102:24
    |
102 | ...   store.dispatch(semio_os_store_space_schema::ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).awai...
    |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_space_schema`
    |
help: there is a crate or module with a similar name
    |
102 -         store.dispatch(semio_os_store_space_schema::ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).await.expect("checkout");
102 +         store.dispatch(semio_os_store_space_member::ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).await.expect("checkout");
    |
help: consider importing one of these enums
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🦀️.rs:1:1
    |
  1 + use crate::ArtifactCommand;
    |
  1 + use semio_os_store_testing_prelude::ArtifactCommand;
    |
help: if you import `ArtifactCommand`, refer to it directly
    |
102 -         store.dispatch(semio_os_store_space_schema::ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).await.expect("checkout");
102 +         store.dispatch(ArtifactCommand::CheckoutCheckpoint { checkpoint_id: first }, &mut identity).await.expect("checkout");
    |
```
