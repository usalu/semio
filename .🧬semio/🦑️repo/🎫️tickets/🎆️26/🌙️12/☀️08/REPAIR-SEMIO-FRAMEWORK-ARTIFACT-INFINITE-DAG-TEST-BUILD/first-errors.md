# 🩹 First Errors of `semio-framework-artifact-infinite-dag` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T17:51:23Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-infinite-board-normal-fill -p semio-os-infinite-board-dag-graph -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🗿️artifacts/🕸️dag/📦️packages/🦀️rust/../.././🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:185)

```text
error[E0277]: the trait bound `NativeSnapshotFailure: OriginalNativeRefusalReceipt` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🗿️artifacts/🕸️dag/📦️packages/🦀️rust/../.././🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:185:49
    |
185 | ...ne;with_original_decode(&native_caller_policy(),SqliteDatabaseLimits::default(),&mut |_| true,&mut |_|true,|_|{},|original_sql,original_owner|(capability.export)("dag.host_snapshot", &dialect, &payload,&mut exported,original_sql,original_owner).result).un...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `OriginalNativeRefusalReceipt` is not implemented for `NativeSnapshotFailure`
    |
help: the following other types implement trait `OriginalNativeRefusalReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/📦️packages/🦀️rust/../../🦀️.rs:10:1
    |
 10 | impl OriginalNativeRefusalReceipt for semio_framework_value::ValueError { fn original_native_receipt(&self) -> semio_framework_valu...
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `JsonBorrowError`
 11 | impl OriginalNativeRefusalReceipt for store::io_schema::IoError { fn original_native_receipt(&self) -> semio_framework_value::retai...
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `IoError`
note: required by a bound in `semio_os_space_testing_sqlite_native_caller::with_original_decode`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/📦️packages/🦀️rust/../../🦀️.rs:14:28
    |
 14 |         pub fn $name<T, E: OriginalNativeRefusalReceipt>(law: &serde_json::Value, limits: SqliteDatabaseLimits, callback: &mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress) -> bool, original_observer: &mut ...
    |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `with_original_decode`
...
 49 | original_native_caller!(with_original_decode, semio_framework_value_native_owned, native_decoding, NativeDecodeControl, NativeSnapshotDecodeOwner, NativeDecodeRetirementRecipient, NativeDecodeProgress, close_decode);
    | -----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
    | |                       |
    | |                       required by a bound in this function
    | in this macro invocation
    = note: this error originates in the macro `original_native_caller` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🗿️artifacts/🕸️dag/📦️packages/🦀️rust/../.././🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:192)

```text
error[E0277]: the trait bound `NativeSnapshotFailure: OriginalNativeRefusalReceipt` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🗿️artifacts/🕸️dag/📦️packages/🦀️rust/../.././🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:192:86
    |
192 | ...ne;with_original_encode(&native_caller_policy(),SqliteDatabaseLimits::default(),&mut |_| true,&mut |_|true,|_|{},|original_sql,original_owner|(capability.import)("dag.host_snapshot", &dialect,&mut original_input,encoding,&mut imported,original_sql,original_owner).result).un...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `OriginalNativeRefusalReceipt` is not implemented for `NativeSnapshotFailure`
    |
help: the following other types implement trait `OriginalNativeRefusalReceipt`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/📦️packages/🦀️rust/../../🦀️.rs:10:1
    |
 10 | impl OriginalNativeRefusalReceipt for semio_framework_value::ValueError { fn original_native_receipt(&self) -> semio_framework_valu...
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `JsonBorrowError`
 11 | impl OriginalNativeRefusalReceipt for store::io_schema::IoError { fn original_native_receipt(&self) -> semio_framework_value::retai...
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `IoError`
note: required by a bound in `semio_os_space_testing_sqlite_native_caller::with_original_encode`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/📦️packages/🦀️rust/../../🦀️.rs:14:28
    |
 14 |         pub fn $name<T, E: OriginalNativeRefusalReceipt>(law: &serde_json::Value, limits: SqliteDatabaseLimits, callback: &mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress) -> bool, original_ob...
    |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `with_original_encode`
...
 50 | original_native_caller!(with_original_encode, semio_framework_value, native_encoding, NativeEncodeControl, NativeSnapshotEncodeOwner, NativeEncodeRetirementRecipient, NativeEncodeProgress, close_encode);
    | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
    | |                       |
    | |                       required by a bound in this function
    | in this macro invocation
    = note: this error originates in the macro `original_native_caller` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🗿️artifacts/🕸️dag/📦️packages/🦀️rust/../../🧵️retained/🧪️tests/🔬️unit/🦀️.rs:310)

```text
error[E0499]: cannot borrow `sequence` as mutable more than once at a time
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🗿️artifacts/🕸️dag/📦️packages/🦀️rust/../../🧵️retained/🧪️tests/🔬️unit/🦀️.rs:310:187
    |
304 |  let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(91),Generation(7),StepBudget::new(1<<24,999,grant),cancel.clone(),||Some(1),&mut sequence,&mut receipt);
    |                                                                                                                                                         ------------- first mutable borrow occurs here
...
310 |  while !native.terminal_is_empty(){let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(91),Generation(7),StepBudget::new(1<<24,999,grant),cancel.clone(),||Some(1),&mut sequence,&m...
    |                                                                                                                                                                                           ^^^^^^^^^^^^^ second mutable borrow occurs here
311 | }
    | - first borrow might be used here, when `cx` is dropped and runs the `Drop` code for type `StepContext`
```
