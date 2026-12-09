# 🩹 First Errors of `semio-os-mcp-schema` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T08:44:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/📦️packages/🦀️rust/../../../🧬️schema/🧪️tests/💡️borrowed-wire/🦀️.rs:6)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/📦️packages/🦀️rust/../../../🧬️schema/🧪️tests/💡️borrowed-wire/🦀️.rs:6:1041
   |
 6 | ..._this_thread(||cursor.close_step(g));let p=step.result.unwrap().progress();assert!(p.fits(g));assert_eq!((heap.requested_bytes,he...
   |                          ---------- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                          |
   |                          arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🎒️pack/🔤️json/🧱️core/📦️packages/🦀️rust/../../../🎛️controlled-and-borrowed-bridge/🫗️sink/🦀️.rs:94:9
   |
94 |  pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetire...
   |         ^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/📦️packages/🦀️rust/../../../🧬️schema/🧪️tests/💡️borrowed-wire/🦀️.rs:6)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📐️schema-contract/📦️packages/🦀️rust/../../../🧬️schema/🧪️tests/💡️borrowed-wire/🦀️.rs:6:1056
  |
6 | ...ions_on_this_thread(||cursor.close_step(g));let p=step.result.unwrap().progress();assert!(p.fits(g));assert_eq!((heap.requested_by...
  |                                                           ^^^^^^ unknown field
```
