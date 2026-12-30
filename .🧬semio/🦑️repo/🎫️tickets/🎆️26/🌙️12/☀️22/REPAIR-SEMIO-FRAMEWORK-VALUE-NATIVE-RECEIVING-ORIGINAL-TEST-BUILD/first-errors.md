# 🩹 First Errors of `semio-framework-value-native-receiving-original` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:27Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-native-reservation -p semio-framework-value-native-source -p semio-framework-value-native-tree-engine -p semio-framework-value-native-record-machine -p semio-framework-value-native-list-receiver -p semio-framework-value-native-default -p semio-framework-value-native-owned -p semio-framework-value-native-storage -p semio-framework-value-native-shared-engine -p semio-framework-value-native-owned-try-map -p semio-framework-value-native-schema-engine -p semio-framework-value-native-schema -p semio-framework-value-native-receiving-contract -p semio-framework-value-native-receiver-protocol -p semio-framework-value-native-receiving-original -p semio-framework-value-native-decoding-continuation -p semio-framework-value-testing-presence-retirement -p semio-framework-value-testing-allocator -p semio-framework-value-testing-effect-bank -p semio-framework-value-testing-admission -p semio-framework-value-tests -p semio-framework-value-tests-2 -p semio-framework-value-tests-3 -p semio-framework-value-native-dynamic-clone`

## Error 1 (🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:106)

```text
error: couldn't read `🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/📦️packages/🦀️rust/../../🧪️tests/own-recovery.json`: No such file or directory (os error 2)
   --> 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:106:49
    |
106 |  let law:serde_json::Value=serde_json::from_str(include_str!("own-recovery.json")).unwrap();
    |                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
