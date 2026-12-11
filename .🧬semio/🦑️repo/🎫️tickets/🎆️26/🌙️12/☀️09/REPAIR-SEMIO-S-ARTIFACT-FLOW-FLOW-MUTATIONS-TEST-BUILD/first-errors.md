# 🩹 First Errors of `semio-s-artifact-flow-flow-mutations` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:29)

```text
error[E0407]: method `retirement` is not a member of trait `semio_framework_value::RetireOwned`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:29:2
   |
29 |  fn retirement(self)->Box<dyn semio_framework_value::retirement::RetirementCursor>{Box::new(semio_framework_value::retirement::arc_custody::SharedControlledRetirement::lease(self.0))}
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a member of trait `semio_framework_value::RetireOwned`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧩️node/🧪️laws/🦀️.rs:18)

```text
error[E0425]: cannot find function `widget_from_node` in module `crate::schema`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧩️node/🧪️laws/🦀️.rs:18:51
   |
18 |   let node=node(case);let expected=crate::schema::widget_from_node(&node);let mut caller=caller();let mut decoder=OriginalJobDecodeO...
   |                                                   ^^^^^^^^^^^^^^^^ not found in `crate::schema`
   |
help: consider importing one of these functions
   |
 2 + use crate::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
 2 + use semio_s_artifact_flow_flow_config::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
 2 + use semio_s_artifact_flow_flow_diff::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
 2 + use semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
   = and 2 other candidates
help: if you import `widget_from_node`, refer to it directly
   |
18 -   let node=node(case);let expected=crate::schema::widget_from_node(&node);let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let g=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};native(&mut caller,&mut decoder,g,|_|Ok(()));let mut work=NodeWork::new();let mut output=None;
18 +   let node=node(case);let expected=widget_from_node(&node);let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let g=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};native(&mut caller,&mut decoder,g,|_|Ok(()));let mut work=NodeWork::new();let mut output=None;
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:6)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:6:482
  |
6 | ...rement.demands(g.maximum_copy_bytes)?};close_original_retained_step(cx,d,|grant|if retirement.is_empty(){let turn=retirement.begin...
  |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing this function
  |
2 + use semio_framework_job::close_original_retained_step;
  |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:15)

```text
error[E0425]: cannot find function `admit_original_construction` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:15:573
    |
 15 | ...t grant=cx.retained_grant();let mut accepted=None;admit_original_construction(cx,&mut accepted,OriginalConstructionDemand{items:...
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/../../🏭️construction/🦀️.rs:365:1
    |
365 | pub fn admit_original_construction_settled<O...rogress)>)->Result<bool,OriginalTurnFailure>{
    | --------------------------------------------...-------------------------------------------- similarly named function `admit_original_construction_settled` defined here
    |
help: a function with a similar name exists
    |
 15 |     "birth"=>{let d=FlowComposedScene::birth_demand();for denied_grant in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let denied=FlowComposedScene::admit(&mut original,denied_grant);assert_eq!(denied.work,0);assert!(denied.result.unwrap().is_none());assert!(original.is_some());}native(&mut caller,&mut decoder,g,|cx|{let d=FlowComposedScene::birth_demand();let grant=cx.retained_grant();let mut accepted=None;admit_original_construction_settled(cx,&mut accepted,OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:0,depth:d.depth},|_|{let turn=FlowComposedScene::admit(&mut original,grant);RetainedWorkOutcome{result:turn.result.and_then(|output|{let Some((scene,p))=output else{return Err(invalid())};owner=Some(scene);Ok(((),p))}),work:turn.work}})?;Ok(())});identity=Some(owner.as_ref().unwrap().source().source_identity())},
    |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        ++++++++
help: consider importing this function
    |
  2 + use semio_framework_job::admit_original_construction;
    |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:28)

```text
error[E0046]: not all trait items implemented, missing: `RetirementCursor`, `retirement_seed`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:28:1
   |
28 | impl<T:semio_framework_value::RetireOwned+Sync>semio_framework_value::RetireOwned for OriginalModelLease<T>{
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `RetirementCursor`, `retirement_seed` in implementation
   |
   = help: implement the missing item: `type RetirementCursor = /* Type */;`
   = help: implement the missing item: `fn retirement_seed(self) -> <Self as semio_framework_value::RetireOwned>::RetirementCursor { todo!() }`
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧩️node/🧪️laws/🦀️.rs:9)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧩️node/🧪️laws/🦀️.rs:9:231
   |
 9 | ...grant|work.close_step(grant))?;Ok(())}));assert!(turn+1<10000)}assert!(work.terminal_is_empty());drop(work);
   |               ^^^^^^^^^^------- argument #2 of type `&mut semio_framework_value::RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧩️node/🦀️.rs:79:9
   |
79 |  pub fn close_step(&mut self,g:RetainedCloneGrant,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
   |         ^^^^^^^^^^                                ----------------------------------------
help: provide the argument
   |
 9 |  work.begin_close();for turn in 0..10000{if work.terminal_is_empty(){break}native(caller,decoder,g,|cx|cx.with_original_retirement(|cx|{let d=work.close_demands(g.maximum_copy_bytes)?;close_original_retained_step(cx,d,|grant|work.close_step(grant, /* &mut semio_framework_value::RetainedAllocationEffect<'_> */))?;Ok(())}));assert!(turn+1<10000)}assert!(work.terminal_is_empty());drop(work);
   |                                                                                                                                                                                                                                                       ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:5)

```text
error[E0277]: the trait bound `T: std::marker::Copy` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:5:354
    |
  5 | ...solute_deadline_us();cx.with_original_work_loan(1,deadline,run)}));let p=caller.receipt();assert_eq!((heap.requested_bytes,heap....
    |                            ^^^^^^^^^^^^^^^^^^^^^^^ the trait `std::marker::Copy` is not implemented for `T`
    |
note: required by a bound in `semio_framework_job::StepContext::<'a>::with_original_work_loan`
   --> 🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../🦀️.rs:397:38
    |
397 |     pub fn with_original_work_loan<R:Copy>(&mut self,requested_fuel:u64,absolute_deadline_us:u64,run:impl FnOnce(&mut Self)->Result...
    |                                      ^^^^ required by this bound in `StepContext::<'a>::with_original_work_loan`
help: consider restricting type parameter `T` with trait `Copy`
    |
  5 | fn native<T: std::marker::Copy>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(g,decoder,|cx|{let deadline=cx.original_absolute_deadline_us();cx.with_original_work_loan(1,deadline,run)}));let p=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));result.unwrap()}
    |            +++++++++++++++++++
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:6)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/../🪆️composed-source/🧵️assembly/🧪️scene.rs:6:735
   |
 6 | ...))),work:turn.work}}else{retirement.step_granted(grant)})?;Ok(())}));assert!(turn+1<200,"original scene retirement exhausted actu...
   |                                        ^^^^^^^^^^^^ ----- argument #1 of type `usize` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:45:12
   |
45 |     pub fn step_granted(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let gra...
   |            ^^^^^^^^^^^^
help: provide the argument
   |
 6 | fn retire(scene:&mut Option<FlowComposedScene>,retirement:&mut RetainedCloneClose,caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant){for turn in 0..200{if scene.is_none()&&retirement.is_empty(){return}native(caller,decoder,g,|cx|cx.with_original_retirement(|cx|{let d=if retirement.is_empty(){retirement.next_owner_demands::<FlowComposedScene>(scene.is_some(),&None,g.maximum_copy_bytes)?}else{retirement.demands(g.maximum_copy_bytes)?};close_original_retained_step(cx,d,|grant|if retirement.is_empty(){let turn=retirement.begin_granted(scene,grant);RetainedWorkOutcome{result:turn.result.map(|s|s.unwrap_or(RetainedCloneStep::Progress(Default::default()))),work:turn.work}}else{retirement.step_granted(/* usize */, grant)})?;Ok(())}));assert!(turn+1<200,"original scene retirement exhausted actual one-fuel frames")}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            ++++++++++++
```
