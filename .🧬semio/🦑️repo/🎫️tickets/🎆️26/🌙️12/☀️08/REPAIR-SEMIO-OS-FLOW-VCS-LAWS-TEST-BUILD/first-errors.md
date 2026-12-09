# 🩹 First Errors of `semio-os-flow-vcs-laws` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:00:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🪜️retained-helpers-and-ordered-layout-laws/🦀️.rs:87)

```text
error[E0423]: expected value, found type alias `FlowSnapshotRetirementFactory`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🪜️retained-helpers-and-ordered-layout-laws/🦀️.rs:87:96
   |
87 |     let admission=semio_framework_value::retained_clone::RetainedCloneGrant::one_capacity_turn(FlowSnapshotRetirementFactory.retirem...
   |                                                                                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: use the path separator to refer to an item
   |
87 -     let admission=semio_framework_value::retained_clone::RetainedCloneGrant::one_capacity_turn(FlowSnapshotRetirementFactory.retirement_birth_bytes(&snapshot),1);
87 +     let admission=semio_framework_value::retained_clone::RetainedCloneGrant::one_capacity_turn(FlowSnapshotRetirementFactory::retirement_birth_bytes(&snapshot),1);
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🪜️retained-helpers-and-ordered-layout-laws/🦀️.rs:88)

```text
error[E0423]: expected value, found type alias `FlowSnapshotRetirementFactory`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🪜️retained-helpers-and-ordered-layout-laws/🦀️.rs:88:25
   |
88 |     let admit=|snapshot|FlowSnapshotRetirementFactory.retire(snapshot,admission).unwrap_or_else(|(error,_)|panic!("Flow shared reade...
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: use the path separator to refer to an item
   |
88 -     let admit=|snapshot|FlowSnapshotRetirementFactory.retire(snapshot,admission).unwrap_or_else(|(error,_)|panic!("Flow shared reader admission refused: {error}")).0;
88 +     let admit=|snapshot|FlowSnapshotRetirementFactory::retire(snapshot,admission).unwrap_or_else(|(error,_)|panic!("Flow shared reader admission refused: {error}")).0;
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:184)

```text
error[E0616]: field `phase` of struct `semio_os_flow_vcs::surface_owner_action_and_cursor::FlowVcsCursor` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:184:35
    |
184 |         let actual = match cursor.phase {
    |                                   ^^^^^ private field
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:211)

```text
error[E0616]: field `kind` of struct `semio_os_flow_vcs::surface_owner_action_and_cursor::FlowVcsCursor` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:211:35
    |
211 |         let actual = match cursor.kind {
    |                                   ^^^^ private field
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:229)

```text
error[E0616]: field `current` of struct `semio_os_flow_vcs::surface_owner_action_and_cursor::FlowVcsCursor` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:229:93
    |
229 |         || target.get("current").is_some_and(|value| value.as_u64() != u64::try_from(cursor.current).ok())
    |                                                                                             ^^^^^^^ private field
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:240)

```text
error[E0616]: field `target` of struct `semio_os_flow_vcs::surface_owner_action_and_cursor::FlowVcsCursor` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🎬️oracle-cases-and-hostile-sessions/🦀️.rs:240:96
    |
240 |     let candidate = session.document.as_ref().and_then(|document| document.versions.get(cursor.target));
    |                                                                                                ^^^^^^ private field
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🧬️fixture-byte-authority-and-cancel-vectors/🦀️.rs:173)

```text
error[E0616]: field `phase` of struct `semio_os_flow_vcs::surface_owner_action_and_cursor::FlowVcsCursor` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🧬️fixture-byte-authority-and-cancel-vectors/🦀️.rs:173:41
    |
173 |                     if operation.cursor.phase == FlowVcsCursorPhase::PublishPage && operation.cursor.visibility_published {
    |                                         ^^^^^ private field
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🛑️transfer-cancel-and-document-replacement-laws/🦀️.rs:142)

```text
error[E0616]: field `phase` of struct `semio_os_flow_vcs::surface_owner_action_and_cursor::FlowVcsCursor` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️flow-vcs/🛑️transfer-cancel-and-document-replacement-laws/🦀️.rs:142:72
    |
142 |     while session.operations[slot].as_ref().expect("operation").cursor.phase != FlowVcsCursorPhase::RetireRedo {
    |                                                                        ^^^^^ private field
```
