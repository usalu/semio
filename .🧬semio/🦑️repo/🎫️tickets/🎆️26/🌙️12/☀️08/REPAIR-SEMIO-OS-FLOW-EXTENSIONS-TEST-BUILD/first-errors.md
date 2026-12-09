# 🩹 First Errors of `semio-os-flow-extensions` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/../🧪️tests/🔬️unit/♻️evaluation-capacity.rs:99)

```text
error[E0433]: cannot find module or crate `semio_framework_pack` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/../🧪️tests/🔬️unit/♻️evaluation-capacity.rs:99:26
   |
99 |             let limits = semio_framework_pack::record::DecodeOptions::default().limits;
   |                          ^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack`
   |
help: there is a crate or module with a similar name
   |
99 -             let limits = semio_framework_pack::record::DecodeOptions::default().limits;
99 +             let limits = semio_framework_trace::record::DecodeOptions::default().limits;
   |
help: consider importing one of these structs
   |
 3 + use pack::record::DecodeOptions;
   |
 3 + use semio_framework_artifact_flow_flow::os_pack::record::DecodeOptions;
   |
 3 + use semio_framework_artifact_flow_flow::os_spr::DecodeOptions;
   |
help: if you import `DecodeOptions`, refer to it directly
   |
99 -             let limits = semio_framework_pack::record::DecodeOptions::default().limits;
99 +             let limits = DecodeOptions::default().limits;
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/../🧪️tests/🔬️unit/♻️evaluation-capacity.rs:100)

```text
error[E0433]: cannot find module or crate `semio_framework_pack` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/../🧪️tests/🔬️unit/♻️evaluation-capacity.rs:100:25
    |
100 |             let reply = semio_framework_pack::record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
    |                         ^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_pack`
    |
help: there is a crate or module with a similar name
    |
100 -             let reply = semio_framework_pack::record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
100 +             let reply = semio_framework_trace::record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
    |
help: consider importing one of these modules
    |
  3 + use pack::record;
    |
  3 + use semio_framework_artifact_flow_flow::os_pack::record;
    |
help: if you import `record`, refer to it directly
    |
100 -             let reply = semio_framework_pack::record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
100 +             let reply = record::decode_value_record_body_exact(&bytes, 1, &limits).unwrap();
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:311)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:311:315
    |
311 | ...ap)=observe(||close.step(grant));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_...
    |                        ^^^^-------
    |                            ||
    |                            |expected `usize`, found `RetainedCloneGrant`
    |                            argument #2 of type `&mut protocol::RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
311 -    for turn in 0..100000{if close.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap(),..grant};let(result,heap)=observe(||close.step(grant));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));allocated+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999,"original insertion close stalled")}
311 +    for turn in 0..100000{if close.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap(),..grant};let(result,heap)=observe(||close.step(/* usize */, /* &mut protocol::RetainedAllocationEffect<'_> */));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));allocated+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999,"original insertion close stalled")}
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:311)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:311:347
    |
311 | ...ipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retai...
    |               ^^^^^^ method not found in `RetainedWorkPoll<neural_engine::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317:316
    |
317 | ...t(result,heap)=observe(||close.step(RetainedCloneGrant{maximum_items:0,..grant}));assert_eq!(result.unwrap().progress(),Default:...
    |                                   ^^^^---------------------------------------------
    |                                       ||
    |                                       |expected `usize`, found `RetainedCloneGrant`
    |                                       argument #2 of type `&mut protocol::RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
317 -     for turn in 0..100000{if close.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap(),..grant};let(result,heap)=observe(||close.step(RetainedCloneGrant{maximum_items:0,..grant}));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(result,heap)=observe(||close.step(grant));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));allocated+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999,"cancelled insertion close stalled");}
317 +     for turn in 0..100000{if close.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap(),..grant};let(result,heap)=observe(||close.step(/* usize */, /* &mut protocol::RetainedAllocationEffect<'_> */));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(result,heap)=observe(||close.step(grant));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));allocated+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999,"cancelled insertion close stalled");}
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317:385
    |
317 | ...eq!(result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(result,heap)...
    |               ^^^^^^ method not found in `RetainedWorkPoll<neural_engine::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317:519
    |
317 | ...ap)=observe(||close.step(grant));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_...
    |                        ^^^^-------
    |                            ||
    |                            |expected `usize`, found `RetainedCloneGrant`
    |                            argument #2 of type `&mut protocol::RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
317 -     for turn in 0..100000{if close.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap(),..grant};let(result,heap)=observe(||close.step(RetainedCloneGrant{maximum_items:0,..grant}));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(result,heap)=observe(||close.step(grant));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));allocated+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999,"cancelled insertion close stalled");}
317 +     for turn in 0..100000{if close.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap(),..grant};let(result,heap)=observe(||close.step(RetainedCloneGrant{maximum_items:0,..grant}));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(result,heap)=observe(||close.step(/* usize */, /* &mut protocol::RetainedAllocationEffect<'_> */));let receipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));allocated+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999,"cancelled insertion close stalled");}
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📦️packages/🦀️rust/../../📥️request/🦀️.rs:317:551
    |
317 | ...ipt=result.unwrap().progress();assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retai...
    |               ^^^^^^ method not found in `RetainedWorkPoll<neural_engine::RetainedCloneStep, OriginalRetirementFailure>`
```
