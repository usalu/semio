# 🩹 First Errors of `semio-s-artifact-stdio-csv-io-registry` (tests)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T02:47:03Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.toml --jobs 1 -p semio-s-artifact-stdio-csv-editor -p semio-s-artifact-stdio-csv-io-registry -p semio-s-artifact-stdio-csv-schema -p semio-s-artifact-stdio-csv-snapshot -p semio-s-artifact-stdio-csv-mutations -p semio-s-artifact-stdio-csv`

## Error 1 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79:240
   |
79 | ...&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,...
   |                                   ^^^^^^^^^^^^^^^^^                                 --- argument #4 of type `&mut std::option::Option<Result<IoOutcome<SqliteDatabase>, protocol::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
79 -  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
79 +  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema, &dialect, &payload, /* &mut std::option::Option<Result<IoOutcome<SqliteDatabase>, protocol::semio_framework_io_schema::IoError>> */, sql, native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |
```

## Error 2 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79:240
   |
79 | ...ive|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let ...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<_, _>`, found `RetainedWorkOutcome<(), _>`
   |
   = note: expected enum `Result<_, _>`
            found struct `RetainedWorkOutcome<(), NativeSnapshotFailure>`
help: try wrapping the expression in a variant of `Result`
   |
79 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|Ok((provider.export)(&codec.schema,&dialect,&payload,sql,native))).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |                                                                                                                                                                                                                                                +++                                                             +
79 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|Err((provider.export)(&codec.schema,&dialect,&payload,sql,native))).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |                                                                                                                                                                                                                                                ++++                                                             +
```

## Error 3 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79:604
   |
79 | ...true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){asser...
   |                           ^^^^^^^^^^^^^^^^^                                                     --- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, protocol::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
79 -  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
79 +  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema, &dialect, &mut original_input, encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, protocol::semio_framework_io_schema::IoError>> */, sql, native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |
```

## Error 4 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79:604
   |
79 | ...,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(o...
   |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<_, _>`, found `RetainedWorkOutcome<(), _>`
   |
   = note: expected enum `Result<_, _>`
            found struct `RetainedWorkOutcome<(), NativeSnapshotFailure>`
help: try wrapping the expression in a variant of `Result`
   |
79 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|Ok((provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native)));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            +++                                                                                 +
79 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|Err((provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native)));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            ++++                                                                                 +
```

## Error 5 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79:973
   |
79 | ...,|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------- argument #4 of type `&mut std::option::Option<Result<CsvSnapshot, SqliteStageFailure<CsvSnapshot, NativeSnapshotFailure>>>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:22:8
   |
22 |     fn decode_sqlite_snapshot_native(_payload:&semio_framework_io_schema::IoPayload,control:&mut semio_framework_io_sqlite_snapshot:...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
79 -  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
79 +  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload, sql, native, /* &mut std::option::Option<Result<CsvSnapshot, SqliteStageFailure<CsvSnapshot, NativeSnapshotFailure>>> */)).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |
```

## Error 6 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:79:973
   |
79 | ...,|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap();assert_eq!...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<_, _>`, found `RetainedWorkOutcome<(), _>`
   |
   = note: expected enum `Result<_, _>`
            found struct `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: try wrapping the expression in a variant of `Result`
   |
79 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|Ok(<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native))).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             +++                                                                                               +
79 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);let database=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.export)(&codec.schema,&dialect,&payload,sql,native)).unwrap().value;assert_eq!(database,expected);let payload={let original_database=database;let pointer=original_database.tables.as_ptr();let mut original_input=Some(original_database);let result=with_original_encode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|(provider.import)(&codec.schema,&dialect,&mut original_input,encoding,sql,native));if result.is_ok(){assert!(original_input.is_none());}else if let Some(retained)=&original_input{assert_eq!(retained.tables.as_ptr(),pointer);}result}.unwrap().value;let restored=with_original_decode(&native_caller_policy(),Default::default(),&mut |_|true,&mut |_|true,|_|{},|sql,native|Err(<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native))).unwrap();assert_eq!(restored,snapshot);retire_original_output(restored,&native_caller_policy());retire_original_output(payload,&native_caller_policy());}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             ++++                                                                                               +
```

## Error 7 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:85)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:85:223
   |
85 | ...,|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap_err().kind,s...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------- argument #4 of type `&mut std::option::Option<Result<CsvSnapshot, SqliteStageFailure<CsvSnapshot, NativeSnapshotFailure>>>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/📦️packages/🦀️rust/../../📥️lifted/🚪️io/🦀️.rs:22:8
   |
22 |     fn decode_sqlite_snapshot_native(_payload:&semio_framework_io_schema::IoPayload,control:&mut semio_framework_io_sqlite_snapshot:...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
85 -  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);assert_eq!(with_original_decode(&native_caller_policy(),low,&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap_err().kind,store::sqlite_snapshot::ValueRefusalKind::OwnershipLimit);
85 +  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);assert_eq!(with_original_decode(&native_caller_policy(),low,&mut |_|true,&mut |_|true,|_|{},|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload, sql, native, /* &mut std::option::Option<Result<CsvSnapshot, SqliteStageFailure<CsvSnapshot, NativeSnapshotFailure>>> */)).unwrap_err().kind,store::sqlite_snapshot::ValueRefusalKind::OwnershipLimit);
   |
```

## Error 8 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:85)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs:85:223
   |
85 | ...,|sql,native|<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native)).unwrap_err().kind,s...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<_, _>`, found `RetainedWorkOutcome<(), _>`
   |
   = note: expected enum `Result<_, _>`
            found struct `RetainedWorkOutcome<(), SqliteStageFailure<(), NativeSnapshotFailure>>`
help: try wrapping the expression in a variant of `Result`
   |
85 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);assert_eq!(with_original_decode(&native_caller_policy(),low,&mut |_|true,&mut |_|true,|_|{},|sql,native|Ok(<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native))).unwrap_err().kind,store::sqlite_snapshot::ValueRefusalKind::OwnershipLimit);
   |                                                                                                                                                                                                                               +++                                                                                               +
85 |  for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{let payload=csv_native_payload(&snapshot,encoding);assert_eq!(with_original_decode(&native_caller_policy(),low,&mut |_|true,&mut |_|true,|_|{},|sql,native|Err(<CsvSnapshot as ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,sql,native))).unwrap_err().kind,store::sqlite_snapshot::ValueRefusalKind::OwnershipLimit);
   |                                                                                                                                                                                                                               ++++                                                                                               +
```
