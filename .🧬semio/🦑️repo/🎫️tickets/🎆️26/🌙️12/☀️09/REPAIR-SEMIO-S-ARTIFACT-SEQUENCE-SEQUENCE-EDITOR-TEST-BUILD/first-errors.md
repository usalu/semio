# 🩹 First Errors of `semio-s-artifact-sequence-sequence-editor` (tests)

Workspace `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:45:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml --jobs 1 -p semio-s-artifact-sequence-sequence-v1 -p semio-s-artifact-sequence-sequence-editor -p semio-s-artifact-sequence-sequence-inferences -p semio-s-artifact-sequence-sequence-tests -p semio-s-artifact-sequence-sequence-schema -p semio-s-artifact-sequence-sequence`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔄️layout/📦️packages/🦀️rust/././././././../../../../🎭️modes/✏️edit/🪟️windows/📽️main/🎚️config/🧪️tests/🔬️window/🦀️.rs:42)

```text
error[E0433]: cannot find module or crate `semio_framework_value_native_owned` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔄️layout/📦️packages/🦀️rust/././././././../../../../🎭️modes/✏️edit/🪟️windows/📽️main/🎚️config/🧪️tests/🔬️window/🦀️.rs:42:9
   |
42 |     use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_owned`
   |
help: there is a crate or module with a similar name
   |
42 -     use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
42 +     use semio_framework_value_derive::native_decoding::NativeDecodeControl;
   |
```
