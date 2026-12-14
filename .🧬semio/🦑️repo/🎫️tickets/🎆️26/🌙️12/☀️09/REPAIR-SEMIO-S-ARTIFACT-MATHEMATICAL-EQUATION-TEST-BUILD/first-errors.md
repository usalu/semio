# 🩹 First Errors of `semio-s-artifact-mathematical-equation` (tests)

Workspace `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T08:16:51Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml --jobs 4 -p semio-s-artifact-mathematical-equation-editor -p semio-s-artifact-mathematical-equation-examples -p semio-s-artifact-mathematical-equation-inferences -p semio-s-artifact-mathematical-equation-schema -p semio-s-artifact-mathematical-equation-snapshot -p semio-s-artifact-mathematical-equation-mutations -p semio-s-artifact-mathematical-equation-leaf-tests -p semio-s-artifact-mathematical-equation-mut-family -p semio-s-artifact-mathematical-equation-update-graph -p semio-s-artifact-mathematical-equation`

## Error 1 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17:938
   |
17 | ...tive_owner|(provider.export)(&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner))...
   |               ^^^^^^^^^^^^^^^^^                                 ---------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
17 - fn sqlite_snapshot_equation_actual_erased_binary_text_retain_only_persisted_state(){use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload};let(_,value)=fixture();let limits=SqliteDatabaseLimits::default();let codec=crate::standards::v1::subsets::any::io::io().native.codec;let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.mathematical.equation".into(),standard:"1".into(),subset:"*".into()};let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&value)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&value))};let database=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect, &mut Some(database),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><EquationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(restored,value);}}
17 + fn sqlite_snapshot_equation_actual_erased_binary_text_retain_only_persisted_state(){use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload};let(_,value)=fixture();let limits=SqliteDatabaseLimits::default();let codec=crate::standards::v1::subsets::any::io::io().native.codec;let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.mathematical.equation".into(),standard:"1".into(),subset:"*".into()};let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&value)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&value))};let database=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema, &dialect, &payload, /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect, &mut Some(database),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><EquationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(restored,value);}}
   |
```

## Error 2 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17:1057
   |
17 | ...ue,limits), native_owner)).unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner...
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
17 | fn sqlite_snapshot_equation_actual_erased_binary_text_retain_only_persisted_state(){use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload};let(_,value)=fixture();let limits=SqliteDatabaseLimits::default();let codec=crate::standards::v1::subsets::any::io::io().native.codec;let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.mathematical.equation".into(),standard:"1".into(),subset:"*".into()};let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&value)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&value))};let database=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).result.unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect, &mut Some(database),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><EquationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(restored,value);}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 +++++++
```

## Error 3 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17:1160
   |
17 | ...er|(provider.import)(&codec.schema,&dialect, &mut Some(database),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), n...
   |       ^^^^^^^^^^^^^^^^^                                                      ---------------------------------------------------- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
17 - fn sqlite_snapshot_equation_actual_erased_binary_text_retain_only_persisted_state(){use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload};let(_,value)=fixture();let limits=SqliteDatabaseLimits::default();let codec=crate::standards::v1::subsets::any::io::io().native.codec;let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.mathematical.equation".into(),standard:"1".into(),subset:"*".into()};let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&value)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&value))};let database=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect, &mut Some(database),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><EquationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(restored,value);}}
17 + fn sqlite_snapshot_equation_actual_erased_binary_text_retain_only_persisted_state(){use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload};let(_,value)=fixture();let limits=SqliteDatabaseLimits::default();let codec=crate::standards::v1::subsets::any::io::io().native.codec;let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.mathematical.equation".into(),standard:"1".into(),subset:"*".into()};let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&value)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&value))};let database=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema, &dialect, &mut Some(database), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><EquationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(restored,value);}}
   |
```

## Error 4 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:17:1300
   |
17 | ...ue,limits), native_owner)).unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapsh...
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
17 | fn sqlite_snapshot_equation_actual_erased_binary_text_retain_only_persisted_state(){use {semio_framework_artifact_reference::ArtifactDialect,store::io::IoPayload};let(_,value)=fixture();let limits=SqliteDatabaseLimits::default();let codec=crate::standards::v1::subsets::any::io::io().native.codec;let provider=codec.snapshot_sqlite.as_ref().unwrap();let dialect=ArtifactDialect{artifact_kind:"s.mathematical.equation".into(),standard:"1".into(),subset:"*".into()};let expected=original_owners::with_sqlite_recipient(limits,&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&value)),SnapshotEncoding::Text=>IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&value))};let database=original_owners::with_decoding(|native_owner|(provider.export)(&codec.schema,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(database,expected);let restored=original_owners::with_encoding(|native_owner|(provider.import)(&codec.schema,&dialect, &mut Some(database),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).result.unwrap().value;let restored=match restored{IoPayload::Binary(bytes)=><EquationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),IoPayload::Text(text)=><EquationSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap()};assert_eq!(restored,value);}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    +++++++
```

## Error 5 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33:125
   |
33 | ...er|(provider.import)(crate::MATH_DOCUMENT_SCHEMA,&dialect, &mut Some(expected.clone()),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), n...
   |       ^^^^^^^^^^^^^^^^^                                                                            ---------------------------------------------------- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
33 -   for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::with_encoding(|native_owner|(provider.import)(crate::MATH_DOCUMENT_SCHEMA,&dialect, &mut Some(expected.clone()),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value,expected);}
33 +   for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::with_encoding(|native_owner|(provider.import)(crate::MATH_DOCUMENT_SCHEMA, &dialect, &mut Some(expected.clone()), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value,expected);}
   |
```

## Error 6 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33:287
   |
33 | ...ue,limits), native_owner)).unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_D...
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
33 |   for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::with_encoding(|native_owner|(provider.import)(crate::MATH_DOCUMENT_SCHEMA,&dialect, &mut Some(expected.clone()),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).result.unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value,expected);}
   |                                                                                                                                                                                                                                                                                               +++++++
```

## Error 7 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33:358
   |
33 | ...wner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native...
   |         ^^^^^^^^^^^^^^^^^                                               ---------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
33 -   for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::with_encoding(|native_owner|(provider.import)(crate::MATH_DOCUMENT_SCHEMA,&dialect, &mut Some(expected.clone()),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value,expected);}
33 +   for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::with_encoding(|native_owner|(provider.import)(crate::MATH_DOCUMENT_SCHEMA,&dialect, &mut Some(expected.clone()),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA, &dialect, &payload, /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value,expected);}
   |
```

## Error 8 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:33:491
   |
33 | ...ue,limits), native_owner)).unwrap().value,expected);}
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
33 |   for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=original_owners::with_encoding(|native_owner|(provider.import)(crate::MATH_DOCUMENT_SCHEMA,&dialect, &mut Some(expected.clone()),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).unwrap().value;assert_eq!(original_owners::with_decoding(|native_owner|(provider.export)(crate::MATH_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner)).result.unwrap().value,expected);}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           +++++++
```
