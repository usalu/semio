# 🩹 First Errors of `semio-os-kernel-db-engine-handle` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:23:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🎫️handle/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:26)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🎫️handle/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:26:34
   |
26 |         actor: protocol::ActorId(actor.to_string()),
   |                ----------------- ^^^^^^^^^^^^^^^^^ expected `SharedUtf8`, found `String`
   |                |
   |                arguments to this struct are incorrect
   |
note: tuple struct defined here
  --> 🧰️framework/🔨️modules/📡️replication/🆔️ids/📦️packages/🦀️rust/../../🦀️.rs:23:12
   |
23 | pub struct ActorId(pub semio_framework_value::SharedUtf8);
   |            ^^^^^^^
help: call `Into::into` on this expression to convert `std::string::String` into `SharedUtf8`
   |
26 |         actor: protocol::ActorId(actor.to_string().into()),
   |                                                   +++++++
```

## Error 2 (/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/macros.rs:48)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🎫️handle/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:79:29
   |
79 |     oversize.diff.payload = vec![0; ARTIFACT_SUBMIT_OPERATION_BYTES as usize + 1];
   |     ---------------------   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<{integer}>`
   |     |
   |     expected due to the type of this binding
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<{integer}>`
```
