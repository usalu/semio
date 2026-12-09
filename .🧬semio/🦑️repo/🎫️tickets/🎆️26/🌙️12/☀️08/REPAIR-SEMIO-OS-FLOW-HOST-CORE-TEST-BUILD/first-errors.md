# 🩹 First Errors of `semio-os-flow-host-core` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs:11)

```text
error[E0425]: cannot find type `Arc` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs:11:13
   |
11 |   let infos:Arc<HistoryFoldIndex<String,OperatorInfo>>=Arc::new(flow_operator_registry().operator_infos().map(|info|(info.id.clone()...
   |             ^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::canvas::Arc;
   |
 2 + use std::sync::Arc;
   |
 2 + use semio_framework_canvas::Arc;
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs:11)

```text
error[E0433]: cannot find type `Arc` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../✏️host-authoring/🧭️domain-plans/🧪️laws/🦀️.rs:11:56
   |
11 |   let infos:Arc<HistoryFoldIndex<String,OperatorInfo>>=Arc::new(flow_operator_registry().operator_infos().map(|info|(info.id.clone()...
   |                                                        ^^^ use of undeclared type `Arc`
   |
help: consider importing one of these structs
   |
 2 + use crate::canvas::Arc;
   |
 2 + use std::sync::Arc;
   |
 2 + use semio_framework_canvas::Arc;
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:21)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:21:508
    |
 21 | ...ons_on_this_thread(||owner.step(g).unwrap());let p=step.progress();assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.rele...
    |                               ^^^^---
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 21 - fn close_cold<T:RetireOwned>(source:T){let mut owner=ControlledRetirement::new(source).unwrap_or_else(|_|panic!("original Flow test owner retirement"));for _ in 0..10000{if owner.terminal_is_empty(){return}let d=owner.selected_demand(64).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(g).unwrap());let p=step.progress();assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));}panic!("original Flow test owner close")}
 21 + fn close_cold<T:RetireOwned>(source:T){let mut owner=ControlledRetirement::new(source).unwrap_or_else(|_|panic!("original Flow test owner retirement"));for _ in 0..10000{if owner.terminal_is_empty(){return}let d=owner.selected_demand(64).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());let p=step.progress();assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));}panic!("original Flow test owner close")}
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:21)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:21:516
   |
21 | ...r.step(g).unwrap());let p=step.progress();assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_ca...
   |              ^^^^^^ method not found in `RetainedWorkPoll<semio_os_kernel::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:39)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:39:433
    |
 39 | ...(cx,d,|g|{let result=owner.step(g);semio_framework_value::RetainedWorkOutcome{result,work:owner.last_turn_work()}})?;if step.pro...
    |                               ^^^^---
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 39 -  fn close<T:RetireOwned>(&mut self,value:T){let mut owner=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("original domain family close"));while !owner.terminal_is_empty(){self.turn(|cx|cx.with_original_retirement(|cx|{for _ in 0..512{if owner.terminal_is_empty()||cx.should_yield(){break}let d=owner.selected_demand(cx.retained_grant().maximum_copy_bytes)?;let step=close_original_retained_step(cx,d,|g|{let result=owner.step(g);semio_framework_value::RetainedWorkOutcome{result,work:owner.last_turn_work()}})?;if step.progress()==Default::default(){break}}Ok(())}));}}
 39 +  fn close<T:RetireOwned>(&mut self,value:T){let mut owner=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("original domain family close"));while !owner.terminal_is_empty(){self.turn(|cx|cx.with_original_retirement(|cx|{for _ in 0..512{if owner.terminal_is_empty()||cx.should_yield(){break}let d=owner.selected_demand(cx.retained_grant().maximum_copy_bytes)?;let step=close_original_retained_step(cx,d,|g|{let result=owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);semio_framework_value::RetainedWorkOutcome{result,work:owner.last_turn_work()}})?;if step.progress()==Default::default(){break}}Ok(())}));}}
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:39)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/📦️packages/🦀️rust/../../../⚠️errors/📤️domain/🧪️.rs:39:484
   |
39 | ...dWorkOutcome{result,work:owner.last_turn_work()}})?;if step.progress()==Default::default(){break}}Ok(())}));}}
   |                 ^^^^^^ expected `Result<RetainedCloneStep, ValueError>`, found `RetainedWorkPoll<RetainedCloneStep, _>`
   |
   = note: expected enum `Result<semio_os_kernel::RetainedCloneStep, JsonBorrowError>`
              found enum `RetainedWorkPoll<semio_os_kernel::RetainedCloneStep, OriginalRetirementFailure>`
```
