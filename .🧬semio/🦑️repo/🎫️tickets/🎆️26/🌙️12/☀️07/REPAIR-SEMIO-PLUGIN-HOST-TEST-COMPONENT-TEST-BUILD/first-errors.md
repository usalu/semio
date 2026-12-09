# 🩹 First Errors of `semio-plugin-host-test-component` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:41:39Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-document-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:92)

```text
error[E0433]: cannot find `test_allocation` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:92:33
   |
92 |    let (result,requests)=crate::test_allocation::observe(||operation(&mut control,&mut input));result.unwrap();
   |                                 ^^^^^^^^^^^^^^^ could not find `test_allocation` in the crate root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/💰️release/🦀️.rs:30)

```text
error[E0433]: cannot find `test_allocation` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/💰️release/🦀️.rs:30:9
   |
30 |  crate::test_allocation::observe_backing(||match operation(){
   |         ^^^^^^^^^^^^^^^ could not find `test_allocation` in the crate root
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/💰️release/🦀️.rs:47)

```text
error[E0433]: cannot find `test_allocation` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/💰️release/🦀️.rs:47:44
   |
47 |   let (_,requested,actual_released)=crate::test_allocation::observe_backing(||drop(prebuilt));
   |                                            ^^^^^^^^^^^^^^^ could not find `test_allocation` in the crate root
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/💰️release/🦀️.rs:76)

```text
error[E0433]: cannot find `test_allocation` in `crate`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/💰️release/🦀️.rs:76:25
   |
76 |       let actual=crate::test_allocation::observed_requested_bytes().unwrap_or(0);
   |                         ^^^^^^^^^^^^^^^ could not find `test_allocation` in the crate root
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:21)

```text
error[E0061]: this function takes 6 arguments but 5 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:21:280
   |
21 | ...ecodeOwner::new(&mut native,grant);(codec.export)(schema,dialect,payload,sql,&mut owner)
   |                                       ^^^^^^^^^^^^^^                        --- argument #4 of type `&mut std::option::Option<Result<IoOutcome<dsl::semio_framework_io_sqlite_snapshot::SqliteDatabase>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
21 -  let grant=original_native_grant();let mut observe=|_|true;let mut native=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);let mut owner=store::io::control::NativeSnapshotDecodeOwner::new(&mut native,grant);(codec.export)(schema,dialect,payload,sql,&mut owner)
21 +  let grant=original_native_grant();let mut observe=|_|true;let mut native=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(grant.maximum_capacity_bytes,&mut observe);let mut owner=store::io::control::NativeSnapshotDecodeOwner::new(&mut native,grant);(codec.export)(schema, dialect, payload, /* &mut std::option::Option<Result<IoOutcome<dsl::semio_framework_io_sqlite_snapshot::SqliteDatabase>, dsl::semio_framework_io_schema::IoError>> */, sql, &mut owner)
   |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:21)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:21:280
   |
20 | ..._>)->semio_framework::io_schema::IoResult<SqliteDatabase>{
   |         ---------------------------------------------------- expected `Result<IoOutcome<SqliteDatabase>, IoError>` because of return type
21 | ...store::io::control::NativeSnapshotDecodeOwner::new(&mut native,grant);(codec.export)(schema,dialect,payload,sql,&mut owner)
   |                                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<IoOutcome<SqliteDatabase>, _>`, found `RetainedWorkOutcome<(), _>`
   |
   = note: expected enum `Result<IoOutcome<dsl::semio_framework_io_sqlite_snapshot::SqliteDatabase>, dsl::semio_framework_io_schema::IoError>`
            found struct `RetainedWorkOutcome<(), NativeSnapshotFailure>`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p7d7e47/z/semio_plugin_host_test_component-05d6d3d559326d7c.long-type-7201526216176956240.txt'
   = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:24)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:24:250
   |
24 | ...er::new(&mut native,grant);(codec.import)(schema,dialect,&mut Some(database),encoding,sql,&mut owner)
   |                               ^^^^^^^^^^^^^^                                             --- argument #5 of type `&mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>>` is missing
   |
help: provide the argument
   |
24 -  let grant=original_native_grant();let mut observe=|_|true;let mut native=semio_framework_value::NativeEncodeControl::new(grant.maximum_capacity_bytes,&mut observe);let mut owner=store::io::control::NativeSnapshotEncodeOwner::new(&mut native,grant);(codec.import)(schema,dialect,&mut Some(database),encoding,sql,&mut owner)
24 +  let grant=original_native_grant();let mut observe=|_|true;let mut native=semio_framework_value::NativeEncodeControl::new(grant.maximum_capacity_bytes,&mut observe);let mut owner=store::io::control::NativeSnapshotEncodeOwner::new(&mut native,grant);(codec.import)(schema, dialect, &mut Some(database), encoding, /* &mut std::option::Option<Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>> */, sql, &mut owner)
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:24)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust/../../🧬️schema/📸️snapshot/🧪️tests/🪶️sqlite/🦀️.rs:24:250
   |
23 | ...tControl<'_>)->semio_framework::io_schema::IoResult<store::io::IoPayload>{
   |                   ---------------------------------------------------------- expected `Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>` because of return type
24 | ...Owner::new(&mut native,grant);(codec.import)(schema,dialect,&mut Some(database),encoding,sql,&mut owner)
   |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<IoOutcome<IoPayload>, IoError>`, found `RetainedWorkOutcome<(), _>`
   |
   = note: expected enum `Result<IoOutcome<IoPayload>, dsl::semio_framework_io_schema::IoError>`
            found struct `RetainedWorkOutcome<(), NativeSnapshotFailure>`
```
