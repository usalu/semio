# 🩹 First Errors of `semio-s-artifact-flow-flow-unit-tests` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🔗️connect-media-ports/🧪️tests/🔬️unit/🦀️.rs:52)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🔗️connect-media-ports/🧪️tests/🔬️unit/🦀️.rs:52:46
    |
 52 |                 match emit.prepare_child_one(grant).unwrap() {
    |                            ----------------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                            |
    |                            arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🦀️.rs:561:12
    |
561 |     pub fn prepare_child_one(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<ChildEmitPreparatio...
    |            ^^^^^^^^^^^^^^^^^
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🔗️connect-media-ports/🧪️tests/🔬️unit/🦀️.rs:26)

```text
error[E0599]: no method named `close_child_one` found for struct `semio_plugin::Emit<Mutation, ConfigMutation, DraftMutation>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🔗️connect-media-ports/🧪️tests/🔬️unit/🦀️.rs:26:22
   |
26 | ...emit.close_child_one(grant).expect("granted child close").is_none() { empty = true; break; }
   |         ^^^^^^^^^^^^^^^
...
67 | ...empty = drain_children!(emit, fixture["closeSteps"].as_u64().unwrap(), fixture["closeGrant"].as_u64().unwrap() as usize);
   |            ---------------------------------------------------------------------------------------------------------------- in this macro invocation
   |
   = note: this error originates in the macro `drain_children` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🔗️connect-media-ports/🧪️tests/🔬️unit/🦀️.rs:26)

```text
error[E0599]: no method named `close_child_one` found for struct `semio_plugin::Emit<Mutation, ConfigMutation, DraftMutation>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🔗️connect-media-ports/🧪️tests/🔬️unit/🦀️.rs:26:22
   |
26 | ...it.close_child_one(grant).expect("granted child close").is_none() { empty = true; break; }
   |       ^^^^^^^^^^^^^^^
...
73 | ...  let empty = drain_children!(emit, fixture["closeSteps"].as_u64().unwrap(), fixture["closeGrant"].as_u64().unwrap() as usize);
   |                  ---------------------------------------------------------------------------------------------------------------- in this macro invocation
   |
   = note: this error originates in the macro `drain_children` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:44)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:44:361
    |
 44 | ...(cx,d,|g|{let result=close.step(g);RetainedWorkOutcome{result,work:close.last_turn_work()}})?;Ok(())})).unwrap();}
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
 44 -  for _ in 0..OriginalFixtureCaller::maximum_turns(){if close.terminal_is_empty(){break}let cx=app.1.cx();let d=close.selected_demand(cx.retained_grant().maximum_copy_bytes).unwrap();let deadline=cx.original_absolute_deadline_us();cx.with_original_retirement(|cx|cx.with_original_work_loan(1,deadline,|cx|{close_original_retained_step(cx,d,|g|{let result=close.step(g);RetainedWorkOutcome{result,work:close.last_turn_work()}})?;Ok(())})).unwrap();}
 44 +  for _ in 0..OriginalFixtureCaller::maximum_turns(){if close.terminal_is_empty(){break}let cx=app.1.cx();let d=close.selected_demand(cx.retained_grant().maximum_copy_bytes).unwrap();let deadline=cx.original_absolute_deadline_us();cx.with_original_retirement(|cx|cx.with_original_work_loan(1,deadline,|cx|{close_original_retained_step(cx,d,|g|{let result=close.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);RetainedWorkOutcome{result,work:close.last_turn_work()}})?;Ok(())})).unwrap();}
    |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:44)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:44:389
   |
44 | ...dWorkOutcome{result,work:close.last_turn_work()}})?;Ok(())})).unwrap();}
   |                 ^^^^^^ expected `Result<RetainedCloneStep, ValueError>`, found `RetainedWorkPoll<RetainedCloneStep, _>`
   |
   = note: expected enum `Result<RetainedCloneStep, JsonBorrowError>`
              found enum `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:52)

```text
error[E0308]: arguments to this function are incorrect
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:52:14
     |
  52 |     assert!(!std::sync::Arc::ptr_eq(&a.neural_cache(), &b.neural_cache()));
     |              ^^^^^^^^^^^^^^^^^^^^^^
     |
note: expected `&Arc<_, _>`, found `&SharedOwner<NeuralCache>`
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:52:37
     |
  52 |     assert!(!std::sync::Arc::ptr_eq(&a.neural_cache(), &b.neural_cache()));
     |                                     ^^^^^^^^^^^^^^^^^
     = note: expected reference `&SharedAllocation<_, _>`
                found reference `&SharedOriginalStorage<NeuralCache>`
note: expected `&Arc<_, _>`, found `&SharedOwner<NeuralCache>`
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../🎮️commands/🧮️evaluate/🧪️tests/🔬️unit/🦀️.rs:52:56
     |
  52 |     assert!(!std::sync::Arc::ptr_eq(&a.neural_cache(), &b.neural_cache()));
     |                                                        ^^^^^^^^^^^^^^^^^
     = note: expected reference `&SharedAllocation<_, _>`
                found reference `&SharedOriginalStorage<NeuralCache>`
note: associated function defined here
    --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/sync.rs:2166:12
     |
2166 |     pub fn ptr_eq(this: &Self, other: &Self) -> bool {
     |            ^^^^^^
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././../../../📥️native-resolve/🦀️.rs:23)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././../../../📥️native-resolve/🦀️.rs:23:402
   |
23 | ...t turn=close.begin_granted(&mut owned,grant);RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::P...
   |                 -------------            ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:40:12
   |
40 |     pub fn begin_granted<T:RetireOwned>(&mut self,value:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWor...
   |            ^^^^^^^^^^^^^
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././../../../📥️native-resolve/🦀️.rs:23)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././../../../📥️native-resolve/🦀️.rs:23:550
   |
23 | ...urn.work}}else{close.step_granted(grant)});let p=turn.result.unwrap().progress();assert!(turn.work<=1&&p.fits(grant));assert_eq!(...
   |                         ^^^^^^^^^^^^-------
   |                                     ||
   |                                     |expected `usize`, found `RetainedCloneGrant`
   |                                     argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:45:12
   |
45 |     pub fn step_granted(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let gra...
   |            ^^^^^^^^^^^^
help: provide the argument
   |
23 -   for _ in 0..32768{if owned.is_none()&&close.is_empty(){break}let d=close.next_owner_demands::<Owned>(owned.is_some(),&None,4096).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let(turn,born,freed)=observe(||if close.is_empty(){let turn=close.begin_granted(&mut owned,grant);RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))),work:turn.work}}else{close.step_granted(grant)});let p=turn.result.unwrap().progress();assert!(turn.work<=1&&p.fits(grant));assert_eq!((born,freed),(p.retained_capacity_bytes,p.released_bytes));births+=born;releases+=freed;turns+=1;}
23 +   for _ in 0..32768{if owned.is_none()&&close.is_empty(){break}let d=close.next_owner_demands::<Owned>(owned.is_some(),&None,4096).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let(turn,born,freed)=observe(||if close.is_empty(){let turn=close.begin_granted(&mut owned,grant);RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))),work:turn.work}}else{close.step_granted(/* usize */, /* &mut RetainedAllocationEffect<'_> */)});let p=turn.result.unwrap().progress();assert!(turn.work<=1&&p.fits(grant));assert_eq!((born,freed),(p.retained_capacity_bytes,p.released_bytes));births+=born;releases+=freed;turns+=1;}
   |
```
