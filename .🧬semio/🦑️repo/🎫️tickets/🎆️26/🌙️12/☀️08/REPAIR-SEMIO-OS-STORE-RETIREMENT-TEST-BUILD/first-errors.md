# 🩹 First Errors of `semio-os-store-retirement` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:6)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:6:1296
    |
  6 | ...n_this_thread(||retirement.step(g).unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_byt...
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
  6 -   for ordinal in 0..cut{let mut record=None;for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:0,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.take_next_into(&mut record,denied));assert_eq!(result.unwrap(),Some(Default::default()));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(record.is_none());assert_eq!(owner.peek().unwrap().as_ptr(),pointers[ordinal].0);assert_eq!(owner.backing_bytes(),backing);}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.take_next_into(&mut record,g));let progress=result.unwrap().unwrap();assert!(progress.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));let record=record.unwrap();assert_eq!(record,format!("source-{ordinal}"));assert_eq!((record.as_ptr(),record.capacity()),pointers[ordinal]);assert_eq!(owner.backing_bytes(),backing);let mut retirement=semio_framework_value::retirement::controlled::ControlledRetirement::new(record).ok().unwrap();for _ in 0..4096{if retirement.terminal_is_empty(){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||retirement.step(g).unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}assert!(retirement.terminal_is_empty());}
  6 +   for ordinal in 0..cut{let mut record=None;for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:0,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.take_next_into(&mut record,denied));assert_eq!(result.unwrap(),Some(Default::default()));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(record.is_none());assert_eq!(owner.peek().unwrap().as_ptr(),pointers[ordinal].0);assert_eq!(owner.backing_bytes(),backing);}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.take_next_into(&mut record,g));let progress=result.unwrap().unwrap();assert!(progress.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));let record=record.unwrap();assert_eq!(record,format!("source-{ordinal}"));assert_eq!((record.as_ptr(),record.capacity()),pointers[ordinal]);assert_eq!(owner.backing_bytes(),backing);let mut retirement=semio_framework_value::retirement::controlled::ControlledRetirement::new(record).ok().unwrap();for _ in 0..4096{if retirement.terminal_is_empty(){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||retirement.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}assert!(retirement.terminal_is_empty());}
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:6)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:6:1304
  |
6 | ...retirement.step(g).unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress...
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7:726
    |
  7 | ..._this_thread(||owner.close_step(denied).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.request...
    |                         ^^^^^^^^^^--------
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
  7 -   for _ in 0..100000{if owner.terminal_is_empty(){break}let d=owner.demands(g.maximum_copy_bytes).unwrap();for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_release_bytes:d.release_bytes.saturating_sub(1),..g}]{if denied==g||d.copy_bytes==0&&denied.maximum_copy_bytes!=g.maximum_copy_bytes||d.capacity_bytes==0&&denied.maximum_capacity_bytes!=g.maximum_capacity_bytes||d.release_bytes==0&&denied.maximum_release_bytes!=g.maximum_release_bytes{continue}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(denied).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(g).result.unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
  7 +   for _ in 0..100000{if owner.terminal_is_empty(){break}let d=owner.demands(g.maximum_copy_bytes).unwrap();for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_release_bytes:d.release_bytes.saturating_sub(1),..g}]{if denied==g||d.copy_bytes==0&&denied.maximum_copy_bytes!=g.maximum_copy_bytes||d.capacity_bytes==0&&denied.maximum_capacity_bytes!=g.maximum_capacity_bytes||d.release_bytes==0&&denied.maximum_release_bytes!=g.maximum_release_bytes{continue}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(g).result.unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7:745
  |
7 | ..._allocations_on_this_thread(||owner.close_step(denied).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(...
  |                                                           ^^^^^^ unknown field
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7:957
    |
  7 | ..._on_this_thread(||owner.close_step(g).result.unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.re...
    |                            ^^^^^^^^^^---
    |                                      ||
    |                                      |expected `usize`, found `RetainedCloneGrant`
    |                                      argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
  7 -   for _ in 0..100000{if owner.terminal_is_empty(){break}let d=owner.demands(g.maximum_copy_bytes).unwrap();for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_release_bytes:d.release_bytes.saturating_sub(1),..g}]{if denied==g||d.copy_bytes==0&&denied.maximum_copy_bytes!=g.maximum_copy_bytes||d.capacity_bytes==0&&denied.maximum_capacity_bytes!=g.maximum_capacity_bytes||d.release_bytes==0&&denied.maximum_release_bytes!=g.maximum_release_bytes{continue}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(denied).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(g).result.unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
  7 +   for _ in 0..100000{if owner.terminal_is_empty(){break}let d=owner.demands(g.maximum_copy_bytes).unwrap();for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_release_bytes:d.release_bytes.saturating_sub(1),..g}]{if denied==g||d.copy_bytes==0&&denied.maximum_copy_bytes!=g.maximum_copy_bytes||d.capacity_bytes==0&&denied.maximum_capacity_bytes!=g.maximum_capacity_bytes||d.release_bytes==0&&denied.maximum_release_bytes!=g.maximum_release_bytes{continue}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(denied).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️packages/🦀️rust/../../📦️backing/📦️paged/🧪️tests/🦀️.rs:7:971
  |
7 | ..._heap_allocations_on_this_thread(||owner.close_step(g).result.unwrap());assert!(step.progress().fits(g));assert_eq!((heap.requeste...
  |                                                           ^^^^^^ unknown field
```
