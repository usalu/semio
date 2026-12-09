# 🩹 First Errors of `semio-plugin-tests-05-3` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:23Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:44)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:44:227
    |
 44 | ...).unwrap(),|grant|output.step(grant)).unwrap();}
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
 44 -  for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){if output.terminal_is_empty(){break}semio_framework_job::close_original_retained_step(&mut cx,output.selected_demand(32768).unwrap(),|grant|output.step(grant)).unwrap();}
 44 +  for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){if output.terminal_is_empty(){break}semio_framework_job::close_original_retained_step(&mut cx,output.selected_demand(32768).unwrap(),|grant|output.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */)).unwrap();}
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:44)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:44:220
   |
44 | ...unwrap(),|grant|output.step(grant)).unwrap();}
   |                    ^^^^^^^^^^^^^^^^^^ expected `RetainedWorkOutcome`, found `RetainedWorkPoll<RetainedCloneStep, _>`
   |
   = note: expected struct `RetainedWorkOutcome`
                found enum `RetainedWorkPoll<store::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:62)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:62:228
    |
 62 | ...).unwrap(),|grant|output.step(grant)).unwrap();}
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
 62 -   for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){if output.terminal_is_empty(){break}semio_framework_job::close_original_retained_step(&mut cx,output.selected_demand(32768).unwrap(),|grant|output.step(grant)).unwrap();}
 62 +   for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){if output.terminal_is_empty(){break}semio_framework_job::close_original_retained_step(&mut cx,output.selected_demand(32768).unwrap(),|grant|output.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */)).unwrap();}
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:62)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/staged-tests.rs:62:221
   |
62 | ...unwrap(),|grant|output.step(grant)).unwrap();}
   |                    ^^^^^^^^^^^^^^^^^^ expected `RetainedWorkOutcome`, found `RetainedWorkPoll<RetainedCloneStep, _>`
   |
   = note: expected struct `RetainedWorkOutcome`
                found enum `RetainedWorkPoll<store::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/auxiliary-tests.rs:12)

```text
error[E0277]: the trait bound `StagedAuxiliaryInput: Copy` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../⚛️reactor/🔄️turn/📥️receiving/auxiliary-tests.rs:12:281
    |
 12 | ...serve_heap_allocations_on_this_thread(||cx.with_retained_loan(denied,|cx|StagedAuxiliaryInput::admit(&mut donor,971,"framework.a...
    |                                               ^^^^^^^^^^^^^^^^^^ the trait `std::marker::Copy` is not implemented for `semio_plugin_reactor_turn::original_receiving::auxiliary::StagedAuxiliaryInput`
    |
    = note: required for `Option<StagedAuxiliaryInput>` to implement `std::marker::Copy`
note: required by a bound in `StepContext::<'a>::with_retained_loan`
   --> 🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../🦀️.rs:380:33
    |
380 |     pub fn with_retained_loan<R:Copy>(&mut self,requested:RetainedCloneGrant,run:impl FnOnce(&mut Self)->Result<R,OriginalTurnFailu...
    |                                 ^^^^ required by this bound in `StepContext::<'a>::with_retained_loan`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p65def8/z/semio_plugin_tests_05_3-be9adac28f139715.long-type-17013430749362300746.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../📜️declaration/👁️view/staged-source-tests.rs:71)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../📜️declaration/👁️view/staged-source-tests.rs:71:98
    |
 71 | ..._on_this_thread(||cx.with_native_receiving(|native|cursor.step(&source,native,&mut output,grant)));
    |                         ^^^^^^^^^^^^^^^^^^^^^ ----------------------------------------------------- argument #1 of type `&mut std::option::Option<OriginalNativeReceivingOutcome>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../🦀️.rs:233:12
    |
233 |     pub fn with_native_receiving(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,operation:impl FnOnce(&mut semio_framewo...
    |            ^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
 71 |             let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_native_receiving(/* &mut std::option::Option<OriginalNativeReceivingOutcome> */, |native|cursor.step(&source,native,&mut output,grant)));
    |                                                                                                                        +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../📜️declaration/👁️view/staged-source-tests.rs:72)

```text
error[E0599]: no method named `progress` found for type `bool` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../📜️declaration/👁️view/staged-source-tests.rs:72:79
   |
72 | ...   let step=result.unwrap();cx.consume_receiving_retained(grant,step.progress()).unwrap();cx.consume_fuel(step.progress().copied_...
   |                                                                         ^^^^^^^^ method not found in `bool`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../📜️declaration/👁️view/staged-source-tests.rs:72)

```text
error[E0599]: no method named `progress` found for type `bool` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫒️tests-05-3/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🔂️reactor-turn/🧱️unit-3/../../../../../📜️declaration/👁️view/staged-source-tests.rs:72:121
   |
72 | ...step.progress()).unwrap();cx.consume_fuel(step.progress().copied_items as u64);let after=cx.retained_progress();assert_eq!((heap....
   |                                                   ^^^^^^^^ method not found in `bool`
```
