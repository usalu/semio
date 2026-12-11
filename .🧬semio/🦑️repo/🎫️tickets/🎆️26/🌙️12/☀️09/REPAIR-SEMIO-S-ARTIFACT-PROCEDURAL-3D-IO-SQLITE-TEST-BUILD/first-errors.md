# 🩹 First Errors of `semio-s-artifact-procedural-3d-io-sqlite` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:00:41Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-retained-commands -p semio-s-artifact-procedural-3d-editor-transient -p semio-s-artifact-procedural-3d-viewer-config -p semio-s-artifact-procedural-3d-viewer-modes -p semio-s-artifact-procedural-3d-viewer-commands -p semio-s-artifact-procedural-3d-viewer-presence -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-viewer-transient -p semio-s-artifact-procedural-3d-examples -p semio-s-artifact-procedural-3d-io-binary -p semio-s-artifact-procedural-3d-io-geometry -p semio-s-artifact-procedural-3d-io-text -p semio-s-artifact-procedural-3d-io-export -p semio-s-artifact-procedural-3d-io-import -p semio-s-artifact-procedural-3d-io -p semio-s-artifact-procedural-3d-mesh-bridge -p semio-s-artifact-procedural-3d-io-sqlite -p semio-s-artifact-procedural-3d-mesh-transform -p semio-s-artifact-procedural-3d-phased-job -p semio-s-artifact-procedural-3d-geometry-compute -p semio-s-artifact-procedural-3d-brep-intersect -p semio-s-artifact-procedural-3d-analysis-check -p semio-s-artifact-procedural-3d-mesh-edit -p semio-s-artifact-procedural-3d-math-vector`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:3)

```text
error[E0432]: unresolved import `crate::snapshot::Generation3dSnapshot`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:3:5
  |
3 | use crate::snapshot::Generation3dSnapshot;
  |     ^^^^^^^^^^^^^^^^^--------------------
  |                      |
  |                      no `Generation3dSnapshot` in `snapshot`
  |
help: consider importing this struct instead
  |
3 - use crate::snapshot::Generation3dSnapshot;
3 + use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
  |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36:529
   |
36 | ...r|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));let input=or...
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:28:8
   |
28 |     fn encode_sqlite_snapshot_native(&self,_encoding:semio_framework_io_sqlite_snapshot::SnapshotEncoding,control:&mut semio_framewo...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
36 -  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};for maximum in[rows-1,rows]{let limits=SqliteDatabaseLimits{max_rows:maximum,..SqliteDatabaseLimits::default()};let output=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));let input=original_owners::with_decoding(|native_owner|Generation3dSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));if maximum==rows{assert_eq!(output.unwrap(),payload);let decoded=Generation3dSnapshotRead::new(input.unwrap());assert_eq!(project(&decoded),project(&source));}else{assert!(output.as_ref().is_err_and(|e|e.message.contains("row")),"output {output:?}");match input{Ok(value)=>{value.retire_sqlite_snapshot();panic!("complete native input admitted excessive semantic rows")},Err(error)=>assert!(error.message.contains("row"),"{error}")}}}}
36 +  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};for maximum in[rows-1,rows]{let limits=SqliteDatabaseLimits{max_rows:maximum,..SqliteDatabaseLimits::default()};let output=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner, /* &mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>> */));let input=original_owners::with_decoding(|native_owner|Generation3dSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));if maximum==rows{assert_eq!(output.unwrap(),payload);let decoded=Generation3dSnapshotRead::new(input.unwrap());assert_eq!(project(&decoded),project(&source));}else{assert!(output.as_ref().is_err_and(|e|e.message.contains("row")),"output {output:?}");match input{Ok(value)=>{value.retire_sqlite_snapshot();panic!("complete native input admitted excessive semantic rows")},Err(error)=>assert!(error.message.contains("row"),"{error}")}}}}
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36:857
   |
36 | ...ert_eq!(output.unwrap(),payload);let decoded=Generation3dSnapshotRead::new(input.unwrap());assert_eq!(project(&decoded),project(&...
   |                   ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
   |
help: one of the expressions' fields has a method of the same name
   |
36 |  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};for maximum in[rows-1,rows]{let limits=SqliteDatabaseLimits{max_rows:maximum,..SqliteDatabaseLimits::default()};let output=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));let input=original_owners::with_decoding(|native_owner|Generation3dSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));if maximum==rows{assert_eq!(output.result.unwrap(),payload);let decoded=Generation3dSnapshotRead::new(input.unwrap());assert_eq!(project(&decoded),project(&source));}else{assert!(output.as_ref().is_err_and(|e|e.message.contains("row")),"output {output:?}");match input{Ok(value)=>{value.retire_sqlite_snapshot();panic!("complete native input admitted excessive semantic rows")},Err(error)=>assert!(error.message.contains("row"),"{error}")}}}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         +++++++
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36)

```text
error[E0599]: no method named `as_ref` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36:1001
   |
36 | ...assert!(output.as_ref().is_err_and(|e|e.message.contains("row")),"output {output:?}");match input{Ok(value)=>{value.retire_sqlite...
   |                   ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
   |
help: one of the expressions' fields has a method of the same name
   |
36 |  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};for maximum in[rows-1,rows]{let limits=SqliteDatabaseLimits{max_rows:maximum,..SqliteDatabaseLimits::default()};let output=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));let input=original_owners::with_decoding(|native_owner|Generation3dSnapshot::decode_sqlite_snapshot_native(&payload,&mut SqliteSnapshotControl::new(&mut |_|true,limits), native_owner));if maximum==rows{assert_eq!(output.unwrap(),payload);let decoded=Generation3dSnapshotRead::new(input.unwrap());assert_eq!(project(&decoded),project(&source));}else{assert!(output.result.as_ref().is_err_and(|e|e.message.contains("row")),"output {output:?}");match input{Ok(value)=>{value.retire_sqlite_snapshot();panic!("complete native input admitted excessive semantic rows")},Err(error)=>assert!(error.message.contains("row"),"{error}")}}}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         +++++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36)

```text
error[E0277]: `SqliteStageFailure<(), NativeSnapshotFailure>` doesn't implement `std::fmt::Debug`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:36:1059
    |
 36 | ..._err_and(|e|e.message.contains("row")),"output {output:?}");match input{Ok(value)=>{value.retire_sqlite_snapshot();panic!("compl...
    |                                                   ^^^^^^^^^^ `SqliteStageFailure<(), NativeSnapshotFailure>` cannot be formatted using `{:?}` because it doesn't implement `std::fmt::Debug`
    |
    = help: the trait `std::fmt::Debug` is not implemented for `SqliteStageFailure<(), NativeSnapshotFailure>`
help: the trait `std::fmt::Debug` is conditionally implemented for `RetainedWorkOutcome<T, E>`
   --> 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/📦️packages/🦀️rust/../../🦀️.rs:156:10
    |
156 | #[derive(Debug)]
    |          ^^^^^
157 | pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{pub result:Result<T,E>,pub work:u128}
    |                                                    - unsatisfied requirement introduced here: `SqliteStageFailure<(), NativeSnapshotFailure>: std::fmt::Debug`
    = note: required for `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>` to implement `std::fmt::Debug`
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:54)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:54:540
   |
54 | ...ce.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length,..SqliteDatabaseLimits::default()}), native_owner)).u...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------------------------------------------------------------------------------------------------------------------------------------------- argument #4 of type `&mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:28:8
   |
28 |     fn encode_sqlite_snapshot_native(&self,_encoding:semio_framework_io_sqlite_snapshot::SnapshotEncoding,control:&mut semio_framewo...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
54 -  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let expected=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};let length=match &expected{store::io::IoPayload::Binary(bytes)=>bytes.len(),store::io::IoPayload::Text(text)=>text.len()};let actual=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length,..SqliteDatabaseLimits::default()}), native_owner)).unwrap();assert_eq!(actual,expected);assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length-1,..SqliteDatabaseLimits::default()}), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
54 +  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let expected=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};let length=match &expected{store::io::IoPayload::Binary(bytes)=>bytes.len(),store::io::IoPayload::Text(text)=>text.len()};let actual=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length,..SqliteDatabaseLimits::default()}), native_owner, /* &mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>> */)).unwrap();assert_eq!(actual,expected);assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length-1,..SqliteDatabaseLimits::default()}), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
   |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:54)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:54:719
   |
54 | ...native_owner)).unwrap();assert_eq!(actual,expected);assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_sna...
   |                   ^^^^^^ method not found in `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
   |
help: one of the expressions' fields has a method of the same name
   |
54 |  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let expected=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};let length=match &expected{store::io::IoPayload::Binary(bytes)=>bytes.len(),store::io::IoPayload::Text(text)=>text.len()};let actual=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length,..SqliteDatabaseLimits::default()}), native_owner)).result.unwrap();assert_eq!(actual,expected);assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length-1,..SqliteDatabaseLimits::default()}), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               +++++++
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:54)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🦀️.rs:54:816
   |
54 | ...ce.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length-1,..SqliteDatabaseLimits::default()}), native_owner)).i...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------------------------------------------------------------------------------------ argument #4 of type `&mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:28:8
   |
28 |     fn encode_sqlite_snapshot_native(&self,_encoding:semio_framework_io_sqlite_snapshot::SnapshotEncoding,control:&mut semio_framewo...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
54 -  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let expected=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};let length=match &expected{store::io::IoPayload::Binary(bytes)=>bytes.len(),store::io::IoPayload::Text(text)=>text.len()};let actual=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length,..SqliteDatabaseLimits::default()}), native_owner)).unwrap();assert_eq!(actual,expected);assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length-1,..SqliteDatabaseLimits::default()}), native_owner)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
54 +  for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let expected=match encoding{SnapshotEncoding::Binary=>store::io::IoPayload::Binary(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source)),SnapshotEncoding::Text=>store::io::IoPayload::Text(<Generation3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&source))};let length=match &expected{store::io::IoPayload::Binary(bytes)=>bytes.len(),store::io::IoPayload::Text(text)=>text.len()};let actual=original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length,..SqliteDatabaseLimits::default()}), native_owner)).unwrap();assert_eq!(actual,expected);assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding, &mut SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits{max_file_bytes:length-1,..SqliteDatabaseLimits::default()}), native_owner, /* &mut std::option::Option<Result<IoPayload, SqliteStageFailure<IoPayload, NativeSnapshotFailure>>> */)).is_err());assert!(original_owners::with_encoding(|native_owner|source.encode_sqlite_snapshot_native(encoding,&mut SqliteSnapshotControl::new(&mut |_|false,SqliteDatabaseLimits::default()), native_owner)).is_err());}
   |
```
