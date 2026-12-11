# 🩹 First Errors of `semio-os` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:43:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance -p semio-os-scale-fixture -p semio-framework-print -p semio-framework-print-tectonic-custody -p semio-framework-print-tests -p semio-framework-course`

## Error 1 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🌱️instances-parameters-and-catalog/🦀️.rs:66)

```text
error[E0425]: cannot find function `open_file_space_backbone` in this scope
  --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🌱️instances-parameters-and-catalog/🦀️.rs:66:21
   |
66 |         let ports = open_file_space_backbone(file.to_str().expect("utf-8 scratch path")).expect("file space port");
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function through its public re-export
  --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🦀️.rs:2:5
   |
 2 +     use crate::open_file_space_backbone;
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:8)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
 --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:8:27
  |
8 |             label: "Draw".into(),
  |                           ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
  |
  = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:177)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:177:31
    |
177 |                 label: "Draw".into(),
    |                               ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:197)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:197:31
    |
197 |                 label: "Draw".into(),
    |                               ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:59)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:59:31
   |
59 |                 label: "Draw".into(),
   |                               ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:79)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:79:31
   |
79 |                 label: "Draw".into(),
   |                               ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:120)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:120:53
    |
120 |                 label: "Playbook Module Procedural".into(),
    |                                                     ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:140)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:140:53
    |
140 |                 label: "Playbook Module Procedural".into(),
    |                                                     ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<LocalizedLabel>`
```
