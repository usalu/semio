# 🩹 First Errors of `semio-os-flow` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:00:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:113)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:113:18
    |
113 |     let source = serde_json::json!({"positions":fixture["transfer"]["position"],"normals":fixture["transfer"]["normal"],"indices":f...
    |                  ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:31)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:31:116
   |
31 | ...body-v1.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mesh pack fixture parses")
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
   |
help: there is a crate or module with a similar name
   |
31 -     semio_framework_pack_json::parse(include_str!("../../../../🧪️tests/🧫️fixtures/🧊️mesh/mesh-pack-body-v1.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mesh pack fixture parses")
31 +     semio_framework_pack_json::parse(include_str!("../../../../🧪️tests/🧫️fixtures/🧊️mesh/mesh-pack-body-v1.json"), semio_framework_canvas::JsonMemberPolicy::Reject).expect("mesh pack fixture parses")
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:96)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:96:130
   |
96 | ...tributes.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
   |
help: there is a crate or module with a similar name
   |
96 -     let fixture=semio_framework_pack_json::parse(include_str!("../../../../🧪️tests/🧫️fixtures/🧊️mesh/mesh-pack-attributes.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
96 +     let fixture=semio_framework_pack_json::parse(include_str!("../../../../🧪️tests/🧫️fixtures/🧊️mesh/mesh-pack-attributes.json"),semio_framework_canvas::JsonMemberPolicy::Reject).unwrap();
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:114)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:114:71
    |
114 |     let source = semio_framework_pack_json::parse(&source.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    |                                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
    |
help: there is a crate or module with a similar name
    |
114 -     let source = semio_framework_pack_json::parse(&source.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
114 +     let source = semio_framework_pack_json::parse(&source.to_string(),semio_framework_canvas::JsonMemberPolicy::Reject).unwrap();
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:125)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:125:148
    |
125 | ...s"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap().to_string());
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
    |
help: there is a crate or module with a similar name
    |
125 -     assert_eq!(encoded["componentReferences"].to_string(),semio_framework_pack_json::parse(&fixture["expected"]["componentReferences"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap().to_string());
125 +     assert_eq!(encoded["componentReferences"].to_string(),semio_framework_pack_json::parse(&fixture["expected"]["componentReferences"].to_string(),semio_framework_canvas::JsonMemberPolicy::Reject).unwrap().to_string());
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:50)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:50:59
   |
50 |     let expected = fixture.get("packBodyBase64").and_then(semio_framework_pack_json::Value::as_str).expect("packBodyBase64");
   |                                                           ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
   |
help: there is a crate or module with a similar name
   |
50 -     let expected = fixture.get("packBodyBase64").and_then(semio_framework_pack_json::Value::as_str).expect("packBodyBase64");
50 +     let expected = fixture.get("packBodyBase64").and_then(semio_framework_canvas::Value::as_str).expect("packBodyBase64");
   |
help: consider importing this enum
   |
12 + use neural_engine::Value;
   |
help: if you import `Value`, refer to it directly
   |
50 -     let expected = fixture.get("packBodyBase64").and_then(semio_framework_pack_json::Value::as_str).expect("packBodyBase64");
50 +     let expected = fixture.get("packBodyBase64").and_then(Value::as_str).expect("packBodyBase64");
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:53)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:53:73
   |
53 | ...ytes").and_then(semio_framework_pack_json::Value::as_u64).expect("packBodyBytes"));
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
   |
help: there is a crate or module with a similar name
   |
53 -     assert_eq!(body.len() as u64, fixture.get("packBodyBytes").and_then(semio_framework_pack_json::Value::as_u64).expect("packBodyBytes"));
53 +     assert_eq!(body.len() as u64, fixture.get("packBodyBytes").and_then(semio_framework_canvas::Value::as_u64).expect("packBodyBytes"));
   |
help: consider importing this enum
   |
12 + use neural_engine::Value;
   |
help: if you import `Value`, refer to it directly
   |
53 -     assert_eq!(body.len() as u64, fixture.get("packBodyBytes").and_then(semio_framework_pack_json::Value::as_u64).expect("packBodyBytes"));
53 +     assert_eq!(body.len() as u64, fixture.get("packBodyBytes").and_then(Value::as_u64).expect("packBodyBytes"));
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:66)

```text
error[E0433]: cannot find module or crate `semio_framework_pack_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/../../🧪️tests/🎒️mesh-pack-wire/🦀️.rs:66:71
   |
66 |     assert_eq!(json_bytes as u64, fixture().get("jsonBytes").and_then(semio_framework_pack_json::Value::as_u64).expect("jsonBytes"));
   |                                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack_json`
   |
help: there is a crate or module with a similar name
   |
66 -     assert_eq!(json_bytes as u64, fixture().get("jsonBytes").and_then(semio_framework_pack_json::Value::as_u64).expect("jsonBytes"));
66 +     assert_eq!(json_bytes as u64, fixture().get("jsonBytes").and_then(semio_framework_canvas::Value::as_u64).expect("jsonBytes"));
   |
help: consider importing this enum
   |
12 + use neural_engine::Value;
   |
help: if you import `Value`, refer to it directly
   |
66 -     assert_eq!(json_bytes as u64, fixture().get("jsonBytes").and_then(semio_framework_pack_json::Value::as_u64).expect("jsonBytes"));
66 +     assert_eq!(json_bytes as u64, fixture().get("jsonBytes").and_then(Value::as_u64).expect("jsonBytes"));
   |
```
