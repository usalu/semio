# 🩹 First Errors of `semio-os-flow-host-laws` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m14 at 2026-12-22T09:54:24Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-invocation -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read -p semio-os-flow-host-receiving -p semio-os-flow-host -p semio-os-flow-host-preview-status -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:57)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:57:40
   |
57 | ...   if let Some(prior)=session.eval_json.take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold("原🌊".repeat(4...
   |                                  ^^^^^^^^^ private field
   |
help: a method `eval_json` also exists, call it with parentheses
   |
57 |             if let Some(prior)=session.eval_json().take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold("原🌊".repeat(4097)));
   |                                                 ++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:57)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:57:86
   |
57 | ...   if let Some(prior)=session.eval_json.take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold("原🌊".repeat(4...
   |                                                                                ^^^^^^^^^ private field
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:143)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:143:79
    |
143 | ...   let mut session=FlowEvalSession::new();if let Some(prior)=session.eval_json.take(){prior.retire_cold();}session.eval_json=Som...
    |                                                                         ^^^^^^^^^ private field
    |
help: a method `eval_json` also exists, call it with parentheses
    |
143 |             let mut session=FlowEvalSession::new();if let Some(prior)=session.eval_json().take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold("原🌊".repeat(4097)));
    |                                                                                        ++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:143)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:143:125
    |
143 | ...ssion.eval_json.take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold("原🌊".repeat(4097)));
    |                                                        ^^^^^^^^^ private field
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:153)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:153:118
    |
153 | ...ytes,heap.released_bytes),(0,0));assert_eq!(session.eval_json.as_ref().unwrap().as_ptr(),pointer);
    |                                                        ^^^^^^^^^ private field
    |
help: a method `eval_json` also exists, call it with parentheses
    |
153 |         assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(session.eval_json().as_ref().unwrap().as_ptr(),pointer);
    |                                                                                                                               ++
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:319)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:319:150
    |
319 | ...;primary.push_str(&text);if let Some(prior)=session.eval_json.take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::fr...
    |                                                        ^^^^^^^^^ private field
    |
help: a method `eval_json` also exists, call it with parentheses
    |
319 |             primary.reserve_exact(fixture["text"]["reservedCapacity"].as_u64().unwrap() as usize);primary.push_str(&text);if let Some(prior)=session.eval_json().take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold(primary));
    |                                                                                                                                                               ++
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:319)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:319:196
    |
319 | ...ssion.eval_json.take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold(primary));
    |                                                        ^^^^^^^^^ private field
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:339)

```text
error[E0616]: field `eval_json` of struct `semio_os_flow_host_session::FlowEvalSessionState` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:339:95
    |
339 | ...   let mut primary=String::new();primary.reserve_exact(65536);if let Some(prior)=session.eval_json.take(){prior.retire_cold();}s...
    |                                                                                             ^^^^^^^^^ private field
    |
help: a method `eval_json` also exists, call it with parentheses
    |
339 |         let mut primary=String::new();primary.reserve_exact(65536);if let Some(prior)=session.eval_json().take(){prior.retire_cold();}session.eval_json=Some(SharedOwner::from_cold(primary));
    |                                                                                                        ++
```
