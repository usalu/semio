# 🩹 First Errors of `semio-s-artifact-demonstrator-playground` (tests)

Workspace `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:33:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.toml --jobs 1 -p semio-s-artifact-demonstrator-playground-editor -p semio-s-artifact-demonstrator-playground-examples -p semio-s-artifact-demonstrator-playground-inferences -p semio-s-artifact-demonstrator-playground-schema -p semio-s-artifact-demonstrator-playground`

## Error 1 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:70)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:70:73
   |
70 | ...er|(provider.export)(crate::PLAYGROUND_DOCUMENT_SCHEMA, &dialect, &payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), n...
   |       ^^^^^^^^^^^^^^^^^                                                        ------------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
70 |             let database = original_owners::with_decoding(|native_owner|(provider.export)(crate::PLAYGROUND_DOCUMENT_SCHEMA, &dialect, &payload, /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).unwrap().value;
   |                                                                                                                                                  +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:70)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:70:242
   |
70 | ...default()), native_owner)).unwrap().value;
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
70 |             let database = original_owners::with_decoding(|native_owner|(provider.export)(crate::PLAYGROUND_DOCUMENT_SCHEMA, &dialect, &payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.unwrap().value;
   |                                                                                                                                                                                                                                                  +++++++
```

## Error 3 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:75)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:75:69
   |
75 | ...er|(provider.import)(crate::PLAYGROUND_DOCUMENT_SCHEMA, &dialect, &mut Some(loaded), encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), n...
   |       ^^^^^^^^^^^^^^^^^                                                                           ------------------------------------------------------------------------------- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
75 |             assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::PLAYGROUND_DOCUMENT_SCHEMA, &dialect, &mut Some(loaded), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).unwrap().value, payload);
   |                                                                                                                                                                 ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:75)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:75:257
   |
75 | ...default()), native_owner)).unwrap().value, payload);
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
75 |             assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::PLAYGROUND_DOCUMENT_SCHEMA, &dialect, &mut Some(loaded), encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.unwrap().value, payload);
   |                                                                                                                                                                                                                                                                 +++++++
```

## Error 5 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:147)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:147:75
    |
147 | ...ce.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).u...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------------------------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:28:8
    |
 28 |     fn encode_sqlite_snapshot_native(&self,_encoding:semio_framework_io_sqlite_snapshot::SnapshotEncoding,control:&mut semio_framew...
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
147 |         let payload = original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner, /* &mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>> */)).unwrap();
    |                                                                                                                                                                                                                +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 6 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:147)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:147:211
    |
147 | ...ative_owner)).unwrap();
    |                  ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
    |
help: one of the expressions' fields has a method of the same name
    |
147 |         let payload = original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.unwrap();
    |                                                                                                                                                                                                                   +++++++
```

## Error 7 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:148)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:148:65
    |
148 | ...er|PlaygroundSnapshot::decode_sqlite_snapshot_native(&payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).u...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------------------------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<PlaygroundSnapshot, SqliteStageFailure<PlaygroundSnapshot, NativeSnapshotFailure>>>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:22:8
    |
 22 |     fn decode_sqlite_snapshot_native(_payload:&semio_framework_io_schema::IoPayload,control:&mut semio_framework_io_sqlite_snapshot...
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
148 |         assert_eq!(original_owners::with_decoding(|native_owner|PlaygroundSnapshot::decode_sqlite_snapshot_native(&payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner, /* &mut std::option::Option<Result<PlaygroundSnapshot, SqliteStageFailure<PlaygroundSnapshot, NativeSnapshotFailure>>> */)).unwrap(), source);
    |                                                                                                                                                                                                                          +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 8 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:148)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
   --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:148:221
    |
148 | ...ative_owner)).unwrap(), source);
    |                  ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
    |
help: one of the expressions' fields has a method of the same name
    |
148 |         assert_eq!(original_owners::with_decoding(|native_owner|PlaygroundSnapshot::decode_sqlite_snapshot_native(&payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.unwrap(), source);
    |                                                                                                                                                                                                                             +++++++
```
