# 🩹 First Errors of `semio-framework-artifact-flow-flow-snapshot-laws` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:94)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:94:24
    |
 94 |                 cursor.step(grant).unwrap();
    |                        ^^^^-------
    |                            ||
    |                            |expected `usize`, found `RetainedCloneGrant`
    |                            argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 94 -                 cursor.step(grant).unwrap();
 94 +                 cursor.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap();
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:94)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:94:36
   |
94 |                 cursor.step(grant).unwrap();
   |                                    ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:110)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:110:48
    |
110 | ...wner(){decode.close_retirement_recipient(grant).expect("the decode recipient closes under the run grant");}
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^-------
    |                                            ||
    |                                            |expected `usize`, found `RetainedCloneGrant`
    |                                            argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🦀️.rs:111:12
    |
111 |     pub fn close_retirement_recipient(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->semio_framework_value_...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
110 -     while decode.has_retirement_owner(){decode.close_retirement_recipient(grant).expect("the decode recipient closes under the run grant");}
110 +     while decode.has_retirement_owner(){decode.close_retirement_recipient(/* usize */, /* &mut RetainedAllocationEffect<'_> */).expect("the decode recipient closes under the run grant");}
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:110)

```text
error[E0599]: no method named `expect` found for enum `RetainedWorkPoll<T, E>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:110:82
    |
110 | ..._recipient(grant).expect("the decode recipient closes under the run grant");}
    |                      ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:111)

```text
error[E0599]: no method named `close_retirement_recipient` found for struct `NativeEncodeControl<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:111:48
    |
111 |     while encode.has_retirement_owner(){encode.close_retirement_recipient(grant).expect("the encode recipient closes under the run ...
    |                                                ^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `close_retirement_recipient_into` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🦀️.rs:132:5
    |
132 |     pub fn close_retirement_recipient_into<'repl...ment::OriginalRetirementFailure>,ValueError>{le...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:328)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:328:50
    |
328 | ...ve|(capability.export)("flow.host_snapshot", &dialect, &payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()),&m...
    |       ^^^^^^^^^^^^^^^^^^^                                           ------------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, IoError>>` is missing
    |
help: provide the argument
    |
328 -         let result = with_native_control(|native|(capability.export)("flow.host_snapshot", &dialect, &payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()),&mut native.snapshot_decode().unwrap()));
328 +         let result = with_native_control(|native|(capability.export)("flow.host_snapshot", &dialect, &payload, /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, IoError>> */, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), &mut native.snapshot_decode().unwrap()));
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:329)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:329:31
    |
329 |         let database = result.unwrap().value;
    |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
    |
help: one of the expressions' fields has a method of the same name
    |
329 |         let database = result.result.unwrap().value;
    |                               +++++++
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:336)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🚪️io/⚖️laws/📦️packages/🦀️rust/../../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:336:51
    |
336 | ...ve|(capability.import)("flow.host_snapshot", &dialect, &mut Some(database), encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()),&m...
    |       ^^^^^^^^^^^^^^^^^^^                                                                ------------------------------------------------------------------------------- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, IoError>>` is missing
    |
help: provide the argument
    |
336 -         let payload = with_native_control(|native|(capability.import)("flow.host_snapshot", &dialect, &mut Some(database), encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()),&mut native.snapshot_encode().unwrap())).unwrap().value;
336 +         let payload = with_native_control(|native|(capability.import)("flow.host_snapshot", &dialect, &mut Some(database), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, IoError>> */, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), &mut native.snapshot_encode().unwrap())).unwrap().value;
    |
```
