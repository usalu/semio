# 🩹 First Errors of `semio-os-channel` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:59:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink -p semio-renderer-wgpu-shell-tests-chrome-3 -p semio-renderer-wgpu-shell-tests-windows-2 -p semio-renderer-wgpu-shell-tests-chrome-1 -p semio-renderer-wgpu-shell-tests-chrome-2 -p semio-renderer-wgpu-browser-worker`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:6)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:6:665
    |
  6 | ..._on_this_thread(||owner.step(denied));let step=result.unwrap();assert_eq!(step.progress(),Default::default());assert_eq!(heap.re...
    |                            ^^^^--------
    |                                ||
    |                                |expected `usize`, found `RetainedCloneGrant`
    |                                argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
  6 -  for _ in 0..200000{if owner.terminal_is_empty(){assert_eq!(born,freed);return}let demand=owner.next_demand(grant.maximum_copy_bytes).unwrap();let mut denied=Vec::new();denied.push(RetainedCloneGrant{maximum_items:0,..grant});denied.push(RetainedCloneGrant{maximum_depth:0,..grant});if demand.copy_bytes>0{denied.push(RetainedCloneGrant{maximum_copy_bytes:0,..grant});}if demand.capacity_bytes>0{denied.push(RetainedCloneGrant{maximum_capacity_bytes:0,..grant});}if demand.release_bytes>0{denied.push(RetainedCloneGrant{maximum_release_bytes:0,..grant});}for denied in denied{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(denied));let step=result.unwrap();assert_eq!(step.progress(),Default::default());assert_eq!(heap.requested_bytes,0);assert_eq!(heap.released_bytes,0);}
  6 +  for _ in 0..200000{if owner.terminal_is_empty(){assert_eq!(born,freed);return}let demand=owner.next_demand(grant.maximum_copy_bytes).unwrap();let mut denied=Vec::new();denied.push(RetainedCloneGrant{maximum_items:0,..grant});denied.push(RetainedCloneGrant{maximum_depth:0,..grant});if demand.copy_bytes>0{denied.push(RetainedCloneGrant{maximum_copy_bytes:0,..grant});}if demand.capacity_bytes>0{denied.push(RetainedCloneGrant{maximum_capacity_bytes:0,..grant});}if demand.release_bytes>0{denied.push(RetainedCloneGrant{maximum_release_bytes:0,..grant});}for denied in denied{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */));let step=result.unwrap();assert_eq!(step.progress(),Default::default());assert_eq!(heap.requested_bytes,0);assert_eq!(heap.released_bytes,0);}
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:6)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:6:695
  |
6 | ...));let step=result.unwrap();assert_eq!(step.progress(),Default::default());assert_eq!(heap.requested_bytes,0);assert_eq!(heap.rele...
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:7)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:7:90
    |
  7 | ...s_on_this_thread(||owner.step(grant));let step=result.unwrap();assert_eq!(heap.requested_bytes,step.progress().retained_capacity...
    |                             ^^^^-------
    |                                 ||
    |                                 |expected `usize`, found `RetainedCloneGrant`
    |                                 argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
  7 -  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(grant));let step=result.unwrap();assert_eq!(heap.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(heap.released_bytes,step.progress().released_bytes);born+=heap.requested_bytes;freed+=heap.released_bytes;
  7 +  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */));let step=result.unwrap();assert_eq!(heap.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(heap.released_bytes,step.progress().released_bytes);born+=heap.requested_bytes;freed+=heap.released_bytes;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:7)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/../../🏛️ownership/🧪️tests/🪦️original/🦀️.rs:7:119
  |
7 | ...));let step=result.unwrap();assert_eq!(heap.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(heap.released_byte...
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```
