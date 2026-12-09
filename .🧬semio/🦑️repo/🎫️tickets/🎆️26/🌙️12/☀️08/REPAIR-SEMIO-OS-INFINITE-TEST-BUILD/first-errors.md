# 🩹 First Errors of `semio-os-infinite` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T08:44:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/../../🌍️world/♻️resources/🧪️tests/🦀️.rs:39)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/../../🌍️world/♻️resources/🧪️tests/🦀️.rs:39:55
   |
39 | ...oot(grant).unwrap().unwrap();let mut sequence=0;let(authority,heap)=observed(WorldCursorWakeAuthority::new);let mut born=heap.req...
   |               ^^^^^^ method not found in `RetainedWorkOutcome<std::option::Option<(CancelToken, RetainedCloneProgress)>>`
   |
help: one of the expressions' fields has a method of the same name
   |
39 |   let(root,root_birth)=CancelToken::admit_root(grant).result.unwrap().unwrap();let mut sequence=0;let(authority,heap)=observed(WorldCursorWakeAuthority::new);let mut born=heap.requested_bytes;let mut released=heap.released_bytes;
   |                                                       +++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/../../🌍️world/♻️resources/🧪️tests/🦀️.rs:46)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/../../🌍️world/♻️resources/🧪️tests/🦀️.rs:46:265
   |
46 | ...ap)=observed(||root.close_step(grant).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_c...
   |                        ---------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                        |
   |                        arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust/../../🛑️cancel/♻️retirement/🦀️.rs:45:12
   |
45 |     pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneS...
   |            ^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/../../🌍️world/♻️resources/🧪️tests/🦀️.rs:46)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/../../🌍️world/♻️resources/🧪️tests/🦀️.rs:46:272
   |
46 | ...lose_step(grant).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.pr...
   |                     ^^^^^^ method not found in `RetainedWorkOutcome<RetainedCloneStep, CancelTokenRetirementError>`
   |
help: one of the expressions' fields has a method of the same name
   |
46 |   assert_eq!(born,released);assert_eq!(observed(||{drop(first);drop(second)}).1.released_bytes,0);let mut root=semio_framework_async::CancelTokenRetirement::from_token(root);let mut freed=0;while !root.terminal_is_empty(){let(step,heap)=observed(||root.close_step(grant).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));freed+=heap.released_bytes;}assert_eq!(freed,root_birth.retained_capacity_bytes);
   |                                                                                                                                                                                                                                                                                +++++++
```
