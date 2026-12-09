# 🩹 First Errors of `semio-os-kernel` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T17:41:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge -p semio-os-infinite-world-host -p semio-os-infinite-world-model -p semio-os-infinite-world-components -p semio-os-infinite-world-scene -p semio-os-infinite-world-cursors -p semio-os-infinite-world-handle-drag -p semio-os-infinite-world-interaction -p semio-os-infinite-board-engine -p semio-os-infinite-board-normal-focus -p semio-os-infinite-board-normal-gestures -p semio-os-infinite-board-normal-scene -p semio-os-infinite-board-normal-model -p semio-os-infinite-board-normal-host`

## Error 1 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📬️command/♻️retirement/🧪️tests/🚪️public/../../../../🧩️composition/📬️publication/🤝️group/🔏️digest/🧪️tests/🦀️.rs:4)

```text
error: unexpected closing delimiter: `}`
 --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📬️command/♻️retirement/🧪️tests/🚪️public/../../../../🧩️composition/📬️publication/🤝️group/🔏️digest/🧪️tests/🦀️.rs:4:208
  |
4 | ...e::{RetirementDemand,retained_clone::{RetainedCloneGrant,RetainedCloneProgress},retirement::controlled::ControlledRetirement},AuthoringWallet,RetainedAllocationEffect,RetainedWorkPoll};
  |       - this opening brace...                                                                                                  - ...matches this closing brace                            ^ unexpected closing delimiter
```

## Error 2 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../🦀️.rs:176)

```text
error[E0050]: method `decode_sqlite_snapshot_native` has 3 parameters but the declaration in trait `decode_sqlite_snapshot_native` has 4
   --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../🦀️.rs:176:47
    |
176 | ...d: &semio_framework_io_schema::IoPayload, control: &mut SqliteSnapshotControl<'_>, native: &mut NativeSnapshotDecodeOwner<'_, '_>) -...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
    |
    = note: `decode_sqlite_snapshot_native` from trait: `fn(&semio_framework_io_schema::IoPayload, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut NativeSnapshotDecodeOwner<'_, '_>, &mut std::option::Option<Result<Self, SqliteStageFailure<Self, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
    |
176 |     fn decode_sqlite_snapshot_native(payload: &semio_framework_io_schema::IoPayload, control: &mut SqliteSnapshotControl<'_>, native: &mut NativeSnapshotDecodeOwner<'_, '_>, output: &mut std::option::Option<Result<Self, SqliteStageFailure<Self, NativeSnapshotFailure>>>) -> Result<Self, ValueError> {
    |                                                                                                                                                                             +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-encoding/🧪️tests/🦀️.rs:93)

```text
error[E0050]: method `encode_sqlite_snapshot_native` has 4 parameters but the declaration in trait `encode_sqlite_snapshot_native` has 5
  --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-encoding/🧪️tests/🦀️.rs:93:38
   |
93 | ...ve(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut NativeSnapshotEncodeOwner<'_, '_>) -...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 5 parameters, found 4
   |
   = note: `encode_sqlite_snapshot_native` from trait: `fn(&Self, semio_framework_io_sqlite_snapshot::SnapshotEncoding, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut dsl::NativeSnapshotEncodeOwner<'_, '_>, &mut std::option::Option<Result<semio_framework_io_schema::IoPayload, SqliteStageFailure<semio_framework_io_schema::IoPayload, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
   |
93 |     fn encode_sqlite_snapshot_native(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut NativeSnapshotEncodeOwner<'_, '_>, output: &mut std::option::Option<Result<semio_framework_io_schema::IoPayload, SqliteStageFailure<semio_framework_io_schema::IoPayload, NativeSnapshotFailure>>>) -> Result<semio_framework_io_schema::IoPayload, ValueError> {
   |                                                                                                                                                                      +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-encoding/🧪️tests/🦀️.rs:122)

```text
error[E0050]: method `encode_sqlite_snapshot_native` has 4 parameters but the declaration in trait `encode_sqlite_snapshot_native` has 5
   --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-encoding/🧪️tests/🦀️.rs:122:38
    |
122 | ...ve(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut NativeSnapshotEncodeOwner<'_, '_>) -...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 5 parameters, found 4
    |
    = note: `encode_sqlite_snapshot_native` from trait: `fn(&Self, semio_framework_io_sqlite_snapshot::SnapshotEncoding, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut dsl::NativeSnapshotEncodeOwner<'_, '_>, &mut std::option::Option<Result<semio_framework_io_schema::IoPayload, SqliteStageFailure<semio_framework_io_schema::IoPayload, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
    |
122 |     fn encode_sqlite_snapshot_native(&self, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>, native_owner: &mut NativeSnapshotEncodeOwner<'_, '_>, output: &mut std::option::Option<Result<semio_framework_io_schema::IoPayload, SqliteStageFailure<semio_framework_io_schema::IoPayload, NativeSnapshotFailure>>>) -> Result<semio_framework_io_schema::IoPayload, ValueError> {
    |                                                                                                                                                                      +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:65)

```text
error[E0050]: method `encode_sqlite_snapshot_native` has 4 parameters but the declaration in trait `encode_sqlite_snapshot_native` has 5
  --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:65:38
   |
65 | ...ve(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotEncodeOwner<'_,'_>)->...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 5 parameters, found 4
   |
   = note: `encode_sqlite_snapshot_native` from trait: `fn(&Self, semio_framework_io_sqlite_snapshot::SnapshotEncoding, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut dsl::NativeSnapshotEncodeOwner<'_, '_>, &mut std::option::Option<Result<semio_framework_io_schema::IoPayload, SqliteStageFailure<semio_framework_io_schema::IoPayload, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
   |
65 |     fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotEncodeOwner<'_,'_>, output: &mut std::option::Option<Result<semio_framework_io_schema::IoPayload, SqliteStageFailure<semio_framework_io_schema::IoPayload, NativeSnapshotFailure>>>)->RetainedWorkOutcome<crate::io_schema::IoPayload,NativeSnapshotFailure>{
   |                                                                                                                                                                         +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 6 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:73)

```text
error[E0050]: method `decode_sqlite_snapshot_native` has 3 parameters but the declaration in trait `decode_sqlite_snapshot_native` has 4
  --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:73:46
   |
73 | ...ad:&crate::io_schema::IoPayload,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotDecodeOwner<'_,'_>)->...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `decode_sqlite_snapshot_native` from trait: `fn(&semio_framework_io_schema::IoPayload, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut NativeSnapshotDecodeOwner<'_, '_>, &mut std::option::Option<Result<Self, SqliteStageFailure<Self, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
   |
73 |     fn decode_sqlite_snapshot_native(payload:&crate::io_schema::IoPayload,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotDecodeOwner<'_,'_>, output: &mut std::option::Option<Result<Self, SqliteStageFailure<Self, NativeSnapshotFailure>>>)->RetainedWorkOutcome<Self,NativeSnapshotFailure>{
   |                                                                                                                                                                              +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 7 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:80)

```text
error[E0050]: method `to_sqlite_database_receiving` has 3 parameters but the declaration in trait `to_sqlite_database_receiving` has 4
  --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:80:37
   |
80 | ...eceiving(&self,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotDecodeOwner<'_,'_>)->RetainedWork...
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `to_sqlite_database_receiving` from trait: `fn(&Self, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut NativeSnapshotDecodeOwner<'_, '_>, &mut std::option::Option<Result<semio_framework_io_sqlite_snapshot::SqliteDatabase, SqliteStageFailure<semio_framework_io_sqlite_snapshot::SqliteDatabase, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
   |
80 |     fn to_sqlite_database_receiving(&self,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotDecodeOwner<'_,'_>, output: &mut std::option::Option<Result<semio_framework_io_sqlite_snapshot::SqliteDatabase, SqliteStageFailure<semio_framework_io_sqlite_snapshot::SqliteDatabase, NativeSnapshotFailure>>>)->RetainedWorkOutcome<SqliteDatabase,NativeSnapshotFailure>{
   |                                                                                                                                              +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 8 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:89)

```text
error[E0050]: method `from_sqlite_database_receiving` has 3 parameters but the declaration in trait `from_sqlite_database_receiving` has 4
  --> 🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/../../🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🪶️native-retirement/🧪️tests/🦀️.rs:89:48
   |
89 | ...base:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotEncodeOwner<'_,'_>)->Retain...
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `from_sqlite_database_receiving` from trait: `fn(&semio_framework_io_sqlite_snapshot::SqliteDatabase, &mut semio_framework_io_sqlite_snapshot::SqliteSnapshotControl<'_>, &mut dsl::NativeSnapshotEncodeOwner<'_, '_>, &mut std::option::Option<Result<Self, SqliteStageFailure<Self, NativeSnapshotFailure>>>) -> RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: add the missing parameter from the trait
   |
89 |     fn from_sqlite_database_receiving(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>,owner:&mut crate::os_store::NativeSnapshotEncodeOwner<'_,'_>, output: &mut std::option::Option<Result<Self, SqliteStageFailure<Self, NativeSnapshotFailure>>>)->RetainedWorkOutcome<Self,NativeSnapshotFailure>{
   |                                                                                                                                                                   +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```
