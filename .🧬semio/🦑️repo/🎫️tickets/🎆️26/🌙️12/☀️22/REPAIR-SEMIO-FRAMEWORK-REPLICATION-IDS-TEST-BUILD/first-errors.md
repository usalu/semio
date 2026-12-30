# 🩹 First Errors of `semio-framework-replication-ids` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-mesh-component-references -p semio-framework-mesh-model -p semio-framework-mesh-engine -p semio-framework-filesystem-workspace -p semio-framework-source-projection -p semio-framework-intrinsic-size -p semio-framework-geometry-primitives -p semio-framework-geometry-vector -p semio-framework-geometry-bulge -p semio-framework-geometry -p semio-framework-geometry-solids -p semio-framework-geometry-skeleton -p semio-framework-compiler -p semio-framework-replication-conflict -p semio-framework-replication-codec -p semio-framework-replication-error -p semio-framework-replication-ids -p semio-framework-replication-edit -p semio-framework-replication-mutation -p semio-framework-replication-mutation-messages -p semio-framework-replication-mutation-messages-tests -p semio-framework-mutation-diff -p semio-framework-replication-retained-diagnostic -p semio-framework-replication-retained-span`

## Error 1 (🔨️modules/📡️replication/🆔️ids/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:3)

```text
error[E0432]: unresolved import `semio_framework_value_native_owned::native_decoding::NativeDecodeConstructionRecipient`
 --> 🔨️modules/📡️replication/🆔️ids/📦️packages/🦀️rust/../../🛬️receiving/🧪️tests/🦀️.rs:3:74
  |
3 | use semio_framework_value_native_owned::native_decoding::{NativeReceiver,NativeDecodeConstructionRecipient};
  |                                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `NativeDecodeConstructionRecipient` in `native_decoding`
  |
help: a similar name exists in the module
  |
3 - use semio_framework_value_native_owned::native_decoding::{NativeReceiver,NativeDecodeConstructionRecipient};
3 + use semio_framework_value_native_owned::native_decoding::{NativeReceiver,OriginalConstructionRecipient};
  |
```
