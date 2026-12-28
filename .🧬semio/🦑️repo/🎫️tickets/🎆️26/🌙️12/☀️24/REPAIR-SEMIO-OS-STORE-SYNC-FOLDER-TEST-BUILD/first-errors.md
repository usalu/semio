# 🩹 First Errors of `semio-os-store-sync-folder` (tests)

Workspace `Cargo.toml`, revision `tree-20261224T0000`, checked on g1-m10 at 2026-12-24T05:00:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-folder -p semio-os-store-sync-native -p semio-os-store-sync-tests-3 -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🧪️tests/👯️archive-pair-source/🦀️.rs:7)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🧪️tests/👯️archive-pair-source/🦀️.rs:7:14
  |
7 |     let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-...
  |              ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
  |
help: there is a crate or module with a similar name
  |
7 -     let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
7 +     let law: semio_framework_hash::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🧪️tests/👯️archive-pair-source/🦀️.rs:7)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🧪️tests/👯️archive-pair-source/🦀️.rs:7:57
  |
7 | ...:serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
  |                         ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
  |
help: there is a crate or module with a similar name
  |
7 -     let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
7 +     let law: semio_framework_value::serde_json::Value = semio_framework_hash::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
  |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:82)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:82:18
   |
82 | ...   let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json"...
   |                ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
   |
help: there is a crate or module with a similar name
   |
82 -         let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
82 +         let law: semio_framework_hash::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:82)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:82:61
   |
82 | ...serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
   |                        ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
   |
help: there is a crate or module with a similar name
   |
82 -         let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
82 +         let law: semio_framework_value::serde_json::Value = semio_framework_hash::serde_json::from_str(include_str!("forked-log.json")).unwrap();
   |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:121)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:121:18
    |
121 | ...   let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json"))...
    |                ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
    |
help: there is a crate or module with a similar name
    |
121 -         let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
121 +         let law: semio_framework_hash::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:121)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:121:61
    |
121 | ...serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
    |                        ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
    |
help: there is a crate or module with a similar name
    |
121 -         let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
121 +         let law: semio_framework_value::serde_json::Value = semio_framework_hash::serde_json::from_str(include_str!("appends.json")).unwrap();
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:151)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:151:18
    |
151 | ...   let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json"))...
    |                ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
    |
help: there is a crate or module with a similar name
    |
151 -         let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
151 +         let law: semio_framework_hash::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:151)

```text
error[E0433]: cannot find module or crate `semio_framework_value` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/../../🧪️tests/💾️durability/🦀️.rs:151:61
    |
151 | ...serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
    |                        ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value`
    |
help: there is a crate or module with a similar name
    |
151 -         let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
151 +         let law: semio_framework_value::serde_json::Value = semio_framework_hash::serde_json::from_str(include_str!("appends.json")).unwrap();
    |
```
