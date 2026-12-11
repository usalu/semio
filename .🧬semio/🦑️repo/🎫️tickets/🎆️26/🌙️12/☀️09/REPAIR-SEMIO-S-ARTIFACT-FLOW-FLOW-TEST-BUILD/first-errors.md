# 🩹 First Errors of `semio-s-artifact-flow-flow` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧩️set-contributions/🧪️tests/🧩️registry/🦀️.rs:8)

```text
error[E0432]: unresolved import `semio_s_artifact_flow_flow::editor::flow::commands::set_contributions::install`
 --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧩️set-contributions/🧪️tests/🧩️registry/🦀️.rs:8:85
  |
8 | use semio_s_artifact_flow_flow::editor::flow::commands::set_contributions::{handle, install, SetContributions};
  |                                                                                     ^^^^^^^ no `install` in `mirror::editor::flow::commands::set_contributions`
```

## Error 2 (���️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13:740
   |
13 | ...er|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), n...
   |       ^^^^^^^^^^^^^^^^^                                               ----------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
13 - #[test]fn sqlite_snapshot_flow_actual_bare_erased_encodings(){let s=fixture();let codec=store::bare_artifact_codec::<FlowSnapshot,crate::FlowMutation>(crate::FLOW_DOCUMENT_SCHEMA);let provider=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.flow.flow".into(),standard:"1".into(),subset:"*".into()};for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<FlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&s)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<FlowSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&s))};let d=original_owners::with_decoding(|native_owner|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA,&dialect, &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value,payload);}}
13 + #[test]fn sqlite_snapshot_flow_actual_bare_erased_encodings(){let s=fixture();let codec=store::bare_artifact_codec::<FlowSnapshot,crate::FlowMutation>(crate::FLOW_DOCUMENT_SCHEMA);let provider=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.flow.flow".into(),standard:"1".into(),subset:"*".into()};for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<FlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&s)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<FlowSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&s))};let d=original_owners::with_decoding(|native_owner|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA, &dialect, &payload, /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA,&dialect, &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value,payload);}}
   |
```

## Error 3 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13:898
   |
13 | ...default()), native_owner)).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with...
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
13 | #[test]fn sqlite_snapshot_flow_actual_bare_erased_encodings(){let s=fixture();let codec=store::bare_artifact_codec::<FlowSnapshot,crate::FlowMutation>(crate::FLOW_DOCUMENT_SCHEMA);let provider=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.flow.flow".into(),standard:"1".into(),subset:"*".into()};for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<FlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&s)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<FlowSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&s))};let d=original_owners::with_decoding(|native_owner|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).result.unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA,&dialect, &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value,payload);}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  +++++++
```

## Error 4 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13:1024
   |
13 | ...er|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA,&dialect, &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), n...
   |       ^^^^^^^^^^^^^^^^^                                                             ----------------------------------------------------------------------------- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
13 - #[test]fn sqlite_snapshot_flow_actual_bare_erased_encodings(){let s=fixture();let codec=store::bare_artifact_codec::<FlowSnapshot,crate::FlowMutation>(crate::FLOW_DOCUMENT_SCHEMA);let provider=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.flow.flow".into(),standard:"1".into(),subset:"*".into()};for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<FlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&s)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<FlowSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&s))};let d=original_owners::with_decoding(|native_owner|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA,&dialect, &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value,payload);}}
13 + #[test]fn sqlite_snapshot_flow_actual_bare_erased_encodings(){let s=fixture();let codec=store::bare_artifact_codec::<FlowSnapshot,crate::FlowMutation>(crate::FLOW_DOCUMENT_SCHEMA);let provider=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.flow.flow".into(),standard:"1".into(),subset:"*".into()};for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<FlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&s)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<FlowSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&s))};let d=original_owners::with_decoding(|native_owner|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA, &dialect, &mut Some(d), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>> */, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value,payload);}}
   |
```

## Error 5 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:13:1196
   |
13 | ...default()), native_owner)).unwrap().value,payload);}}
   |                               ^^^^^^ method not found in `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
13 | #[test]fn sqlite_snapshot_flow_actual_bare_erased_encodings(){let s=fixture();let codec=store::bare_artifact_codec::<FlowSnapshot,crate::FlowMutation>(crate::FLOW_DOCUMENT_SCHEMA);let provider=codec.snapshot_sqlite.unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.flow.flow".into(),standard:"1".into(),subset:"*".into()};for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<FlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&s)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<FlowSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&s))};let d=original_owners::with_decoding(|native_owner|(provider.export)(crate::FLOW_DOCUMENT_SCHEMA,&dialect,&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap().value;assert_eq!(project(&restore(&d).unwrap()),project(&s));assert_eq!(original_owners::with_encoding(|native_owner|(provider.import)(crate::FLOW_DOCUMENT_SCHEMA,&dialect, &mut Some(d),encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).result.unwrap().value,payload);}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            +++++++
```

## Error 6 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:26)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:26:393
   |
26 | ...er|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).u...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------------------------------------ argument #4 of type `&mut std::option::Option<Result<semio_s_artifact_flow_flow_schema::FlowSnapshot, SqliteStageFailure<semio_s_artifact_flow_flow_schema::FlowSnapshot, NativeSnapshotFailure>>>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:22:8
   |
22 |     fn decode_sqlite_snapshot_native(_payload:&semio_framework_io_schema::IoPayload,control:&mut semio_framework_io_sqlite_snapshot:...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
26 -  let source=fixture();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&source)),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&source))};assert_eq!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),source);assert_eq!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),payload);assert!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
26 +  let source=fixture();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&source)),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&source))};assert_eq!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner, /* &mut std::option::Option<Result<semio_s_artifact_flow_flow_schema::FlowSnapshot, SqliteStageFailure<semio_s_artifact_flow_flow_schema::FlowSnapshot, NativeSnapshotFailure>>> */)).unwrap(),source);assert_eq!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),payload);assert!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
   |
```

## Error 7 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:26)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:26:540
   |
26 | ...native_owner)).unwrap(),source);assert_eq!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(enco...
   |                   ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
   |
help: one of the expressions' fields has a method of the same name
   |
26 |  let source=fixture();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&source)),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&source))};assert_eq!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).result.unwrap(),source);assert_eq!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),payload);assert!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            +++++++
```

## Error 8 (📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:26)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:26:620
   |
26 | ...ce.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).u...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------------------------------------ argument #4 of type `&mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:28:8
   |
28 |     fn encode_sqlite_snapshot_native(&self,_encoding:semio_framework_io_sqlite_snapshot::SnapshotEncoding,control:&mut semio_framewo...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
26 -  let source=fixture();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&source)),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&source))};assert_eq!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),source);assert_eq!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),payload);assert!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
26 +  let source=fixture();for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io_schema::IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&source)),SnapshotEncoding::Text=>store::io_schema::IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&source))};assert_eq!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner)).unwrap(),source);assert_eq!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default()), native_owner, /* &mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>> */)).unwrap(),payload);assert!(original_owners::with_decoding(|native_owner|FlowSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
   |
```
