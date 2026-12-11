# 🩹 First Errors of `semio-s-artifact-vcs-vcs` (tests)

Workspace `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T07:05:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml --jobs 1 -p semio-s-artifact-vcs-vcs-v1 -p semio-s-artifact-vcs-vcs-editor -p semio-s-artifact-vcs-vcs-editor-unit-tests -p semio-s-artifact-vcs-vcs-viewer -p semio-s-artifact-vcs-vcs-inferences -p semio-s-artifact-vcs-vcs-schema -p semio-s-artifact-vcs-vcs-tests -p semio-s-artifact-vcs-vcs-mutations -p semio-s-artifact-vcs-vcs`

## Error 1 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:35)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:35:54
   |
35 | ...er|(provider.export)(&codec.schema,&dialect(),&native(&expected,encoding),&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), n...
   |       ^^^^^^^^^^^^^^^^^                                                      ----------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
35 -   let d=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect(),&native(&expected,encoding),&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(d,database(&expected));
35 +   let d=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema, &dialect(), &native(&expected,encoding), /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(d,database(&expected));
   |
```

## Error 2 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:35)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:35:219
   |
35 | ...default()), native_owner)).unwrap().value;assert_eq!(d,database(&expected));
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
35 |   let d=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect(),&native(&expected,encoding),&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).result.unwrap().value;assert_eq!(d,database(&expected));
   |                                                                                                                                                                                                                           +++++++
```

## Error 3 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:37)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:37:60
   |
37 | ...er|(provider.import)(&codec.schema,&dialect(), &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), n...
   |       ^^^^^^^^^^^^^^^^^                                                 ----------------------------------------------------------------------------- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
37 -   let payload=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect(), &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;
37 +   let payload=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema, &dialect(), &mut Some(d), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;
   |
```

## Error 4 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:37)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:37:220
   |
37 | ...default()), native_owner)).unwrap().value;
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
37 |   let payload=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect(), &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).result.unwrap().value;
   |                                                                                                                                                                                                                            +++++++
```

## Error 5 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:38)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:38:59
   |
38 | ...er|VcsSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).u...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------------------------------------ argument #4 of type `&mut std::option::Option<Result<VcsSnapshot, SqliteStageFailure<VcsSnapshot, NativeSnapshotFailure>>>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:22:8
   |
22 |     fn decode_sqlite_snapshot_native(_payload:&semio_framework_io_schema::IoPayload,control:&mut semio_framework_io_sqlite_snapshot:...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
38 -   assert_eq!(original_owners::with_decoding(|native_owner|VcsSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),expected);
38 +   assert_eq!(original_owners::with_decoding(|native_owner|VcsSnapshot::decode_sqlite_snapshot_native(&payload, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner, /* &mut std::option::Option<Result<VcsSnapshot, SqliteStageFailure<VcsSnapshot, NativeSnapshotFailure>>> */)).unwrap(),expected);
   |
```

## Error 6 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:38)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:38:205
   |
38 | ...native_owner)).unwrap(),expected);
   |                   ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
   |
help: one of the expressions' fields has a method of the same name
   |
38 |   assert_eq!(original_owners::with_decoding(|native_owner|VcsSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).result.unwrap(),expected);
   |                                                                                                                                                                                                             +++++++
```

## Error 7 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:65)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:65:317
   |
65 | ...er|VcsSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,restricted), native_owner)).i...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<VcsSnapshot, SqliteStageFailure<VcsSnapshot, NativeSnapshotFailure>>>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:22:8
   |
22 |     fn decode_sqlite_snapshot_native(_payload:&semio_framework_io_schema::IoPayload,control:&mut semio_framework_io_sqlite_snapshot:...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
65 -  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=native(&snapshot,encoding);for restricted in[SqliteDatabaseLimits{max_value_bytes:1,..limits},SqliteDatabaseLimits{max_file_bytes:1,..limits},SqliteDatabaseLimits{max_rows:1,..limits}]{assert!(original_owners::with_decoding(|native_owner|VcsSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,restricted), native_owner)).is_err());}assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1024,..limits})).is_err());}
65 +  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=native(&snapshot,encoding);for restricted in[SqliteDatabaseLimits{max_value_bytes:1,..limits},SqliteDatabaseLimits{max_file_bytes:1,..limits},SqliteDatabaseLimits{max_rows:1,..limits}]{assert!(original_owners::with_decoding(|native_owner|VcsSnapshot::decode_sqlite_snapshot_native(&payload, &mut SqliteSnapshotControl::new(&mut |_|true,restricted), native_owner, /* &mut std::option::Option<Result<VcsSnapshot, SqliteStageFailure<VcsSnapshot, NativeSnapshotFailure>>> */)).is_err());}assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1024,..limits})).is_err());}
   |
```

## Error 8 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:65)

```text
error[E0599]: no method named `is_err` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:65:442
   |
65 | ...native_owner)).is_err());}assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|tr...
   |                   ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
   |
help: one of the expressions' fields has a method of the same name
   |
65 |  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=native(&snapshot,encoding);for restricted in[SqliteDatabaseLimits{max_value_bytes:1,..limits},SqliteDatabaseLimits{max_file_bytes:1,..limits},SqliteDatabaseLimits{max_rows:1,..limits}]{assert!(original_owners::with_decoding(|native_owner|VcsSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,restricted), native_owner)).result.is_err());}assert!(snapshot.preflight_sqlite_snapshot_encoding(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:1024,..limits})).is_err());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                          +++++++
```
