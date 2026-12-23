# 🩹 First Errors of `semio-framework-pixels-vp8l-huffman` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T1200`, checked on g1-m16 at 2026-12-22T20:06:41Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-pixels-jpeg -p semio-framework-pixels-resample -p semio-framework-pixels-image -p semio-framework-pixels-vp8l-job -p semio-framework-pixels-vp8l-entropy -p semio-framework-pixels-vp8l-huffman -p semio-framework-pixels-vp8l -p semio-framework-pixels-raster -p semio-framework-pixels-tiles -p semio-framework-pixels-materialize -p semio-framework-io-sqlite-snapshot-testing-backing -p semio-framework-test-transient-preparation-law -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config`

## Error 1 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️normal/📋️roster/📦️owned.rs:5)

```text
error[E0432]: unresolved import `super::super::super::PrefixTable`
 --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️normal/📋️roster/📦️owned.rs:5:5
  |
5 | use super::super::super::PrefixTable;
  |     ^^^^^^^^^^^^^^^^^^^^^-----------
  |                          |
  |                          no `PrefixTable` in `huffman`
```

## Error 2 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️normal/📋️roster/📦️owned.rs:5)

```text
error[E0432]: unresolved import `super::super::super::PrefixTable`
 --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️normal/📋️roster/📦️owned.rs:5:5
  |
5 | use super::super::super::PrefixTable;
  |     ^^^^^^^^^^^^^^^^^^^^^-----------
  |                          |
  |                          no `PrefixTable` in `huffman`
```
