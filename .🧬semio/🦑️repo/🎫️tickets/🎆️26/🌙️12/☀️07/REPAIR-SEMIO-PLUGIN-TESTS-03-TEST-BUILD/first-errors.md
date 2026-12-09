# 🩹 First Errors of `semio-plugin-tests-03` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:14:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📤️export-credit/../../../../🧪️tests/🔬️app-artifact-media-export-credit/🦀️.rs:92)

```text
error[E0616]: field `inner` of struct `semio_plugin_decl_media::ArtifactOutputChunks` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📤️export-credit/../../../../🧪️tests/🔬️app-artifact-media-export-credit/🦀️.rs:92:28
   |
92 |         let state = chunks.inner.state.try_lock().expect("exclusive producer authority");
   |                            ^^^^^ private field
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13:168
   |
13 | ...oot(stock).unwrap().unwrap();let(authority,_)=JobPayloadAuthority::admit(OperationId(807),Generation(3),stock).unwrap().unwrap();...
   |               ^^^^^^ method not found in `RetainedWorkOutcome<std::option::Option<(CancelToken, RetainedCloneProgress)>>`
   |
help: one of the expressions' fields has a method of the same name
   |
13 |  let((mut parent,mut source),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let(cancel,_)=semio_framework_job::CancelToken::admit_root(stock).result.unwrap().unwrap();let(authority,_)=JobPayloadAuthority::admit(OperationId(807),Generation(3),stock).unwrap().unwrap();let(parent,_)=OriginalCallerSourceParent::admit(authority,cancel,stock).ok().unwrap();(parent,Some(Err(MediaError::Payload("original港".into(),"same original output 源".into()))))});let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let mut sequence=0;let mut recipient=Default::default();let mut cx=parent.borrow_context(StepBudget::new(32768,1500,stock),now_us,&mut sequence,&mut recipient).unwrap();let identity=cx.original_recipient_identity();let mut completion=None;let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactMediaExportCompletion::original_birth_admit(&mut completion,&mut cx));assert!(result.unwrap());let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;let completion=completion.unwrap();let mut published=false;
   |                                                                                                                                                                        +++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13:203
   |
13 | ...nwrap();let(authority,_)=JobPayloadAuthority::admit(OperationId(807),Generation(3),stock).unwrap().unwrap();let(parent,_)=Origina...
   |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------- argument #4 of type `&mut std::option::Option<usize>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/📦️packages/🦀️rust/../../🦀️.rs:20:9
   |
20 |  pub fn admit(operation:OperationId,generation:Generation,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOu...
   |         ^^^^^
help: provide the argument
   |
13 -  let((mut parent,mut source),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let(cancel,_)=semio_framework_job::CancelToken::admit_root(stock).unwrap().unwrap();let(authority,_)=JobPayloadAuthority::admit(OperationId(807),Generation(3),stock).unwrap().unwrap();let(parent,_)=OriginalCallerSourceParent::admit(authority,cancel,stock).ok().unwrap();(parent,Some(Err(MediaError::Payload("original港".into(),"same original output 源".into()))))});let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let mut sequence=0;let mut recipient=Default::default();let mut cx=parent.borrow_context(StepBudget::new(32768,1500,stock),now_us,&mut sequence,&mut recipient).unwrap();let identity=cx.original_recipient_identity();let mut completion=None;let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactMediaExportCompletion::original_birth_admit(&mut completion,&mut cx));assert!(result.unwrap());let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;let completion=completion.unwrap();let mut published=false;
13 +  let((mut parent,mut source),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let(cancel,_)=semio_framework_job::CancelToken::admit_root(stock).unwrap().unwrap();let(authority,_)=JobPayloadAuthority::admit(OperationId(807), Generation(3), stock, /* &mut std::option::Option<usize> */).unwrap().unwrap();let(parent,_)=OriginalCallerSourceParent::admit(authority,cancel,stock).ok().unwrap();(parent,Some(Err(MediaError::Payload("original港".into(),"same original output 源".into()))))});let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let mut sequence=0;let mut recipient=Default::default();let mut cx=parent.borrow_context(StepBudget::new(32768,1500,stock),now_us,&mut sequence,&mut recipient).unwrap();let identity=cx.original_recipient_identity();let mut completion=None;let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactMediaExportCompletion::original_birth_admit(&mut completion,&mut cx));assert!(result.unwrap());let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;let completion=completion.unwrap();let mut published=false;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13:268
   |
13 | ...stock).unwrap().unwrap();let(parent,_)=OriginalCallerSourceParent::admit(authority,cancel,stock).ok().unwrap();(parent,Some(Err(M...
   |           ^^^^^^ method not found in `RetainedWorkOutcome<std::option::Option<(JobPayloadAuthority, RetainedCloneProgress)>>`
   |
help: one of the expressions' fields has a method of the same name
   |
13 |  let((mut parent,mut source),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let(cancel,_)=semio_framework_job::CancelToken::admit_root(stock).unwrap().unwrap();let(authority,_)=JobPayloadAuthority::admit(OperationId(807),Generation(3),stock).result.unwrap().unwrap();let(parent,_)=OriginalCallerSourceParent::admit(authority,cancel,stock).ok().unwrap();(parent,Some(Err(MediaError::Payload("original港".into(),"same original output 源".into()))))});let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);let mut sequence=0;let mut recipient=Default::default();let mut cx=parent.borrow_context(StepBudget::new(32768,1500,stock),now_us,&mut sequence,&mut recipient).unwrap();let identity=cx.original_recipient_identity();let mut completion=None;let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactMediaExportCompletion::original_birth_admit(&mut completion,&mut cx));assert!(result.unwrap());let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;let completion=completion.unwrap();let mut published=false;
   |                                                                                                                                                                                                                                                                            +++++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13)

```text
error[E0599]: no associated function or constant named `admit` found for struct `OriginalCallerSourceParent` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:13:328
    |
 13 | ...inalCallerSourceParent::admit(authority,cancel,stock).ok().unwrap();(parent,Some(Err(MediaError::Payload("original港".into(),"sa...
    |                            ^^^^^ associated function or constant not found in `OriginalCallerSourceParent`
    |
note: if you're trying to build a new `OriginalCallerSourceParent`, consider using `OriginalCallerSourceParent::born` which returns `OriginalCallerSourceParent`
   --> 🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../🎟️source/🦀️.rs:286:2
    |
286 |  pub fn born(original:Option<SealedShared<SourceRoots>>)->Self{Self{original:ManuallyDrop::new(original),retiring:ManuallyDrop::new...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is a method `admit_loan` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../🎟️source/🦀️.rs:106:2
    |
106 |  pub fn admit_loan(&self,output:&mut Option<OriginalCallerSourceLoan>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:16)

```text
error[E0616]: field `inner` of struct `ArtifactMediaExportCompletion` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:16:27
   |
16 |  {let borrowed=completion.inner.state.try_lock().unwrap();let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,...
   |                           ^^^^^ private field
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:17)

```text
error[E0616]: field `inner` of struct `ArtifactMediaExportCompletion` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:17:479
   |
17 | ...urce.is_none()&&published);assert!(matches!(completion.inner.state.try_lock().unwrap().value.as_ref(),Some(Err(MediaError::Payloa...
   |                                                           ^^^^^ private field
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:19)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍊️tests-03/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/📬️media-publication/../../../../📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs:19:498
    |
 19 | ...t cx,demand,|grant|close.step(grant)));let progress=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_by...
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
 19 -  let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::new((duplicate,completion)).unwrap_or_else(|_|panic!("completion source and receiver support controlled retirement"));for turn in 0..256{if close.terminal_is_empty(){break}let demand=close.selected_demand(stock.maximum_copy_bytes).unwrap();let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||close_original_retained_step(&mut cx,demand,|grant|close.step(grant)));let progress=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(progress).unwrap());assert_eq!(cx.original_recipient_identity(),identity);born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<255)}assert!(close.terminal_is_empty());drop(close);drop(cx);
 19 +  let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::new((duplicate,completion)).unwrap_or_else(|_|panic!("completion source and receiver support controlled retirement"));for turn in 0..256{if close.terminal_is_empty(){break}let demand=close.selected_demand(stock.maximum_copy_bytes).unwrap();let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||close_original_retained_step(&mut cx,demand,|grant|close.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */)));let progress=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(progress).unwrap());assert_eq!(cx.original_recipient_identity(),identity);born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<255)}assert!(close.terminal_is_empty());drop(close);drop(cx);
    |
```
