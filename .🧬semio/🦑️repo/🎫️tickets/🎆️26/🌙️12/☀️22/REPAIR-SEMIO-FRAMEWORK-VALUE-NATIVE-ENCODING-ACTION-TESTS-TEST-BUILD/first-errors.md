# 🩹 First Errors of `semio-framework-value-native-encoding-action-tests` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-paged-text -p semio-framework-value -p semio-framework-value-paged -p semio-framework-value-sort -p semio-framework-value-snapshot-read -p semio-framework-value-snapshot-read-registry -p semio-framework-value-snapshot-projection -p semio-framework-value-read -p semio-framework-value-source-hold -p semio-framework-value-native-ordered-engine -p semio-framework-value-ordered -p semio-framework-value-native-encoding -p semio-framework-value-native-encoding-action-tests -p semio-framework-value-native-encoding-tests -p semio-framework-value-native-decoding-retirement -p semio-framework-value-native-decoding-loan -p semio-framework-value-native-receiving-frame -p semio-framework-value-native-shared-slots -p semio-framework-value-native-shared-field -p semio-framework-value-native-decode-handoff -p semio-framework-value-native-decoding -p semio-framework-value-native-outcome -p semio-framework-value-native-number -p semio-framework-value-native-decoding-tests`

## Error 1 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:110)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
   --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:110:47
    |
110 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🎟️action/🧪️tests/🧫️settlement.json")).unwrap();let work_error=Val...
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 2 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:101)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
   --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:101:47
    |
101 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🎟️action/🧪️tests/🧫️settlement.json")).unwrap();let short=crate::R...
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 3 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:89)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
  --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:89:47
   |
89 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🎟️action/🧪️tests/🧫️settlement.json")).unwrap();
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 4 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:65)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
  --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:65:47
   |
65 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🎟️action/🧪️tests/🧫️settlement.json")).unwrap();
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 5 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:48)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
  --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:48:53
   |
48 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🎟️issuer.json")).unwrap();assert_eq!(fixture["a...
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 6 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:41)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
  --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:41:53
   |
41 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🎟️issuer.json")).unwrap();let allowance=fixture...
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 7 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:15)

```text
error[E0433]: cannot find module or crate `semio_framework_test_fixtures` in this scope
  --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../../🎟️action/🧪️tests/🦀️.rs:15:47
   |
15 | ...n::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🎟️action-work.json")).unwrap();
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_test_fixtures`
```

## Error 8 (🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../🎟️eff/🦀️.rs:50)

```text
error[E0433]: cannot find module or crate `semio_framework_value_control_contract` in this scope
  --> 🔨️modules/🌱️value/🛫️encode/🧪️tests/🥣️action/📦️packages/🦀️rust/../../../🎟️eff/🦀️.rs:50:12
   |
50 |  let reply=semio_framework_value_control_contract::OriginalEffectReply::borrow(&mut output).unwrap();
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_control_contract`
   |
   = help: if you wanted to use a crate named `semio_framework_value_control_contract`, use `cargo add semio_framework_value_control_contract` to add it to your `Cargo.toml`
help: consider importing one of these structs
   |
 2 + use crate::OriginalEffectReply;
   |
 2 + use semio_framework_value_native_encoding::OriginalEffectReply;
   |
help: if you import `OriginalEffectReply`, refer to it directly
   |
50 -  let reply=semio_framework_value_control_contract::OriginalEffectReply::borrow(&mut output).unwrap();
50 +  let reply=OriginalEffectReply::borrow(&mut output).unwrap();
   |
```
