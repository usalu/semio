# 🩹 First Errors of `semio-os-store-tests-10` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../📦️codec/🪶️snapshot-capability/🧪️tests/🦀️.rs:8)

```text
error[E0277]: the trait bound `semio_os_store_testing_fixtures::RetainedTextMutation: OpBinaryReceiving` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../📦️codec/🪶️snapshot-capability/🧪️tests/🦀️.rs:8:165
   |
 8 | ...are_artifact_codec::<RetainedTextSnapshot, RetainedTextMutation>("capability.pack") };
   |                                               ^^^^^^^^^^^^^^^^^^^^ the trait `OpBinaryReceiving` is not implemented for `semio_os_store_testing_fixtures::RetainedTextMutation`
   |
   = help: the following other types implement trait `OpBinaryReceiving`:
             SeverityMutation
             SpaceHistoryMutation
             TimestampedMutation
             ValidatedMutation
             semio_os_store_testing_fixtures::demo::DemoMutation
note: required by a bound in `semio_os_store_testing_prelude::bare_artifact_codec`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🏭️factory/📦️packages/🦀️rust/../../📥️lifted/🏪️store/🦀️.rs:77:213
   |
74 | ...fn bare_artifact_codec<P, Mutation>(schema: impl Into<String>) -> ArtifactCodec
   |       ------------------- required by a bound in this function
...
77 | ...Mutation: Clone + semio_os_spr::ColdMutation<P> + self::Mutation<P> + PartialEq + ToValue + FromValue + OpText + OpBinary + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
   |                                                                                                                                                                                                                    ^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `bare_artifact_codec`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:17)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:17:351
    |
 17 | ...thread(||owner.close_step(Default::default()).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.r...
    |                   ^^^^^^^^^^-------------------- argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 17 |         assert_eq!(published,values[..prefix]);let(complete,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.publication_complete());assert_eq!(complete,prefix==values.len());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(Default::default(), /* &mut RetainedAllocationEffect<'_> */).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(owner.backing_bytes(),backing);let(mut born,mut released)=(0,0);
    |                                                                                                                                                                                                                                                                                                                                                                                            +++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:17)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:17:382
   |
17 | ...on_this_thread(||owner.close_step(Default::default()).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(...
   |                                                          ^^^^^^ unknown field
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18:927
    |
 18 | ..._this_thread(||owner.close_step(denied).result);if denied.maximum_depth<demand.depth&&denied.maximum_items>0{assert_eq!(result.u...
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
 18 -         for _ in 0..law["maximumCloseTurns"].as_u64().unwrap(){if owner.terminal_is_empty(){break}let demand=owner.demands(grant.maximum_copy_bytes).unwrap();for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}]{if denied.maximum_items!=0&&(demand.copy_bytes==0&&denied.maximum_copy_bytes!=grant.maximum_copy_bytes||demand.capacity_bytes==0&&denied.maximum_capacity_bytes!=grant.maximum_capacity_bytes||demand.release_bytes==0&&denied.maximum_release_bytes!=grant.maximum_release_bytes){continue}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(denied).result);if denied.maximum_depth<demand.depth&&denied.maximum_items>0{assert_eq!(result.unwrap_err().kind,semio_framework_value::ValueRefusalKind::DepthLimit)}else{assert_eq!(result.unwrap().progress(),Default::default())}assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(owner.demands(grant.maximum_copy_bytes).unwrap(),demand);}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(grant).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(owner.publication_complete());}
 18 +         for _ in 0..law["maximumCloseTurns"].as_u64().unwrap(){if owner.terminal_is_empty(){break}let demand=owner.demands(grant.maximum_copy_bytes).unwrap();for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}]{if denied.maximum_items!=0&&(demand.copy_bytes==0&&denied.maximum_copy_bytes!=grant.maximum_copy_bytes||demand.capacity_bytes==0&&denied.maximum_capacity_bytes!=grant.maximum_capacity_bytes||demand.release_bytes==0&&denied.maximum_release_bytes!=grant.maximum_release_bytes){continue}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result);if denied.maximum_depth<demand.depth&&denied.maximum_items>0{assert_eq!(result.unwrap_err().kind,semio_framework_value::ValueRefusalKind::DepthLimit)}else{assert_eq!(result.unwrap().progress(),Default::default())}assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(owner.demands(grant.maximum_copy_bytes).unwrap(),demand);}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(grant).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(owner.publication_complete());}
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18:946
   |
18 | ...allocations_on_this_thread(||owner.close_step(denied).result);if denied.maximum_depth<demand.depth&&denied.maximum_items>0{assert...
   |                                                          ^^^^^^ unknown field
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18:1383
    |
 18 | ...n_this_thread(||owner.close_step(grant).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress()....
    |                          ^^^^^^^^^^-------
    |                                    ||
    |                                    |expected `usize`, found `RetainedCloneGrant`
    |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 18 -         for _ in 0..law["maximumCloseTurns"].as_u64().unwrap(){if owner.terminal_is_empty(){break}let demand=owner.demands(grant.maximum_copy_bytes).unwrap();for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}]{if denied.maximum_items!=0&&(demand.copy_bytes==0&&denied.maximum_copy_bytes!=grant.maximum_copy_bytes||demand.capacity_bytes==0&&denied.maximum_capacity_bytes!=grant.maximum_capacity_bytes||demand.release_bytes==0&&denied.maximum_release_bytes!=grant.maximum_release_bytes){continue}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(denied).result);if denied.maximum_depth<demand.depth&&denied.maximum_items>0{assert_eq!(result.unwrap_err().kind,semio_framework_value::ValueRefusalKind::DepthLimit)}else{assert_eq!(result.unwrap().progress(),Default::default())}assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(owner.demands(grant.maximum_copy_bytes).unwrap(),demand);}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(grant).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(owner.publication_complete());}
 18 +         for _ in 0..law["maximumCloseTurns"].as_u64().unwrap(){if owner.terminal_is_empty(){break}let demand=owner.demands(grant.maximum_copy_bytes).unwrap();for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_release_bytes:demand.release_bytes.saturating_sub(1),..grant},RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}]{if denied.maximum_items!=0&&(demand.copy_bytes==0&&denied.maximum_copy_bytes!=grant.maximum_copy_bytes||demand.capacity_bytes==0&&denied.maximum_capacity_bytes!=grant.maximum_capacity_bytes||demand.release_bytes==0&&denied.maximum_release_bytes!=grant.maximum_release_bytes){continue}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(denied).result);if denied.maximum_depth<demand.depth&&denied.maximum_items>0{assert_eq!(result.unwrap_err().kind,semio_framework_value::ValueRefusalKind::DepthLimit)}else{assert_eq!(result.unwrap().progress(),Default::default())}assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(owner.demands(grant.maximum_copy_bytes).unwrap(),demand);}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(owner.publication_complete());}
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:18:1401
   |
18 | ..._allocations_on_this_thread(||owner.close_step(grant).result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(ste...
   |                                                          ^^^^^^ unknown field
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:19)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🍯️bin-10/📦️packages/🦀️rust/../../../../♻️retirement/📦️backing/🧪️tests/🦀️.rs:19:632
    |
 19 | ...this_thread(||retirement.step(grant).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_c...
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
 19 -         assert!(owner.terminal_is_empty());let((),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(mut retirement,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value::retirement::controlled::ControlledRetirement::new(published).ok().unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));for _ in 0..law["maximumCloseTurns"].as_u64().unwrap(){if retirement.terminal_is_empty(){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||retirement.step(grant).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}assert!(retirement.terminal_is_empty());assert_eq!(born+initial,released);
 19 +         assert!(owner.terminal_is_empty());let((),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(mut retirement,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value::retirement::controlled::ControlledRetirement::new(published).ok().unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));for _ in 0..law["maximumCloseTurns"].as_u64().unwrap(){if retirement.terminal_is_empty(){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||retirement.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}assert!(retirement.terminal_is_empty());assert_eq!(born+initial,released);
    |
```
