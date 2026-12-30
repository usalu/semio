# 🩹 First Errors of `semio-framework-mesh-engine` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-mesh-component-references -p semio-framework-mesh-model -p semio-framework-mesh-engine -p semio-framework-filesystem-workspace -p semio-framework-source-projection -p semio-framework-intrinsic-size -p semio-framework-geometry-primitives -p semio-framework-geometry-vector -p semio-framework-geometry-bulge -p semio-framework-geometry -p semio-framework-geometry-solids -p semio-framework-geometry-skeleton -p semio-framework-compiler -p semio-framework-replication-conflict -p semio-framework-replication-codec -p semio-framework-replication-error -p semio-framework-replication-ids -p semio-framework-replication-edit -p semio-framework-replication-mutation -p semio-framework-replication-mutation-messages -p semio-framework-replication-mutation-messages-tests -p semio-framework-mutation-diff -p semio-framework-replication-retained-diagnostic -p semio-framework-replication-retained-span`

## Error 1 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:152)

```text
error[E0433]: cannot find module or crate `json` in this scope
   --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:152:34
    |
152 |     let value = json::parse(text,json::JsonMemberPolicy::Reject).expect("expected fixture json parses");
    |                                  ^^^^ use of unresolved module or unlinked crate `json`
    |
    = help: if you wanted to use a crate named `json`, use `cargo add json` to add it to your `Cargo.toml`
help: consider importing this enum
    |
  2 + use semio_framework_pack_json::JsonMemberPolicy;
    |
help: if you import `JsonMemberPolicy`, refer to it directly
    |
152 -     let value = json::parse(text,json::JsonMemberPolicy::Reject).expect("expected fixture json parses");
152 +     let value = json::parse(text,JsonMemberPolicy::Reject).expect("expected fixture json parses");
    |
```

## Error 2 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:153)

```text
error[E0433]: cannot find module or crate `json` in this scope
   --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:153:68
    |
153 |     let floats = |key: &str| -> Vec<f32> { value.get(key).and_then(json::Value::as_array).unwrap().iter().map(|v| v.as_f64().unwrap...
    |                                                                    ^^^^ use of unresolved module or unlinked crate `json`
    |
    = help: if you wanted to use a crate named `json`, use `cargo add json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  2 + use semio_framework_pack_json::Value;
    |
  2 + use serde_json::Value;
    |
help: if you import `Value`, refer to it directly
    |
153 -     let floats = |key: &str| -> Vec<f32> { value.get(key).and_then(json::Value::as_array).unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect() };
153 +     let floats = |key: &str| -> Vec<f32> { value.get(key).and_then(Value::as_array).unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect() };
    |
```

## Error 3 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:154)

```text
error[E0433]: cannot find module or crate `json` in this scope
   --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:154:49
    |
154 |     let indices = value.get("indices").and_then(json::Value::as_array).unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    |                                                 ^^^^ use of unresolved module or unlinked crate `json`
    |
    = help: if you wanted to use a crate named `json`, use `cargo add json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  2 + use semio_framework_pack_json::Value;
    |
  2 + use serde_json::Value;
    |
help: if you import `Value`, refer to it directly
    |
154 -     let indices = value.get("indices").and_then(json::Value::as_array).unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
154 +     let indices = value.get("indices").and_then(Value::as_array).unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    |
```

## Error 4 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:152)

```text
error[E0433]: cannot find module or crate `json` in this scope
   --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:152:17
    |
152 |     let value = json::parse(text,json::JsonMemberPolicy::Reject).expect("expected fixture json parses");
    |                 ^^^^ use of unresolved module or unlinked crate `json`
    |
    = help: if you wanted to use a crate named `json`, use `cargo add json` to add it to your `Cargo.toml`
```

## Error 5 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:11)

```text
error[E0616]: field `parser` of struct `polygon_source::PolygonSourcePreparation` is private
  --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:11:20
   |
11 |  let before=cursor.parser.as_ref().unwrap() as *const json::JsonParseCursor;let refused=step(&mut cursor,&text,work).unwrap();assert...
   |                    ^^^^^^ private field
```

## Error 6 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:11)

```text
error[E0616]: field `stage` of struct `polygon_source::PolygonSourcePreparation` is private
  --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:11:243
   |
11 | ...nt,RetainedCloneProgress::default());assert_eq!(cursor.stage,0);assert_eq!(cursor.parser.as_ref().unwrap() as *const json::JsonPa...
   |                                                           ^^^^^ private field
```

## Error 7 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:11)

```text
error[E0616]: field `parser` of struct `polygon_source::PolygonSourcePreparation` is private
  --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:11:270
   |
11 | ...fault());assert_eq!(cursor.stage,0);assert_eq!(cursor.parser.as_ref().unwrap() as *const json::JsonParseCursor,before);
   |                                                          ^^^^^^ private field
```

## Error 8 (🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:12)

```text
error[E0616]: field `stage` of struct `polygon_source::PolygonSourcePreparation` is private
  --> 🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/../../🚪️io/📝️text/🧪️tests/🧬️ownership/🦀️.rs:12:38
   |
12 |  let mut normal_turns=0;while cursor.stage==0{let grant=cursor.cold_grant(&text,4096,8).unwrap();let result=step(&mut cursor,&text,g...
   |                                      ^^^^^ private field
```
