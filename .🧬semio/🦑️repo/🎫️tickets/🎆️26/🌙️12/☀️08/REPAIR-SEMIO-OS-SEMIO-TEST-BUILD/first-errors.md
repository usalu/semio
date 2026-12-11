# 🩹 First Errors of `semio-os-semio` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:43:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance -p semio-os-scale-fixture -p semio-framework-print -p semio-framework-print-tectonic-custody -p semio-framework-print-tests -p semio-framework-course`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:7)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:7:28
    |
  7 |     assert!(matches!(owner.step(Default::default()).unwrap(),RetainedCloneStep::Progress(progress)if progress==RetainedCloneProgres...
    |                            ^^^^-------------------- argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
  7 |     assert!(matches!(owner.step(Default::default(), /* &mut RetainedAllocationEffect<'_> */).unwrap(),RetainedCloneStep::Progress(progress)if progress==RetainedCloneProgress::default()));
    |                                                   +++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:7)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:7:53
  |
7 | ...efault::default()).unwrap(),RetainedCloneStep::Progress(progress)if progress==RetainedCloneProgress::default()));
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:15)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:15:100
    |
 15 | ...:observe_backing(||owner.step(grant));let progress=step.unwrap().progress();assert_eq!((allocated,released),(progress.retained_c...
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
 15 -         let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||owner.step(grant));let progress=step.unwrap().progress();assert_eq!((allocated,released),(progress.retained_capacity_bytes,progress.released_bytes));assert!(progress.fits(grant));assert_ne!(progress,RetainedCloneProgress::default(),"funded original cleanup must make progress");*total=total.checked_add(progress).unwrap();performed=performed.checked_add(progress).unwrap();
 15 +         let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */));let progress=step.unwrap().progress();assert_eq!((allocated,released),(progress.retained_capacity_bytes,progress.released_bytes));assert!(progress.fits(grant));assert_ne!(progress,RetainedCloneProgress::default(),"funded original cleanup must make progress");*total=total.checked_add(progress).unwrap();performed=performed.checked_add(progress).unwrap();
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:15)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:15:131
   |
15 | ...;let progress=step.unwrap().progress();assert_eq!((allocated,released),(progress.retained_capacity_bytes,progress.released_bytes)...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:35)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:35:24
    |
 35 |         assert!(cursor.step(1,grant,&mut control).unwrap().is_none());
    |                        ^^^^---------------------- argument #4 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🦀️.rs:274:12
    |
274 | ...fn step(&mut self,maximum_units:usize,maximum_copy_bytes:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->...
    |       ^^^^                                                                                                                    ---------------------------------------------------------------
help: provide the argument
    |
 35 -         assert!(cursor.step(1,grant,&mut control).unwrap().is_none());
 35 +         assert!(cursor.step(1, grant, &mut control, /* &mut RetainedAllocationEffect<'_> */).unwrap().is_none());
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:36)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:36:72
    |
 36 | ...(); assert!(cursor.step(0,0,&mut control).unwrap().is_none()); assert_eq!(cursor.position(),before); let before=cursor.progress(...
    |                       ^^^^------------------ argument #4 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🦀️.rs:274:12
    |
274 | ...fn step(&mut self,maximum_units:usize,maximum_copy_bytes:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->...
    |       ^^^^                                                                                                                    ---------------------------------------------------------------
help: provide the argument
    |
 36 -         let output=loop { let before=cursor.position(); assert!(cursor.step(0,0,&mut control).unwrap().is_none()); assert_eq!(cursor.position(),before); let before=cursor.progress();let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||cursor.step(budget.as_u64().unwrap() as usize,grant,&mut control));let after=cursor.progress();assert_eq!((allocated,released),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));if let Some(output)=step.unwrap(){break output;} };
 36 +         let output=loop { let before=cursor.position(); assert!(cursor.step(0, 0, &mut control, /* &mut RetainedAllocationEffect<'_> */).unwrap().is_none()); assert_eq!(cursor.position(),before); let before=cursor.progress();let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||cursor.step(budget.as_u64().unwrap() as usize,grant,&mut control));let after=cursor.progress();assert_eq!((allocated,released),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));if let Some(output)=step.unwrap(){break output;} };
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:36)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:36:275
    |
 36 | ...::observe_backing(||cursor.step(budget.as_u64().unwrap() as usize,grant,&mut control));let after=cursor.progress();assert_eq!((a...
    |                               ^^^^------------------------------------------------------ argument #4 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🦀️.rs:274:12
    |
274 | ...fn step(&mut self,maximum_units:usize,maximum_copy_bytes:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->...
    |       ^^^^                                                                                                                    ---------------------------------------------------------------
help: provide the argument
    |
 36 -         let output=loop { let before=cursor.position(); assert!(cursor.step(0,0,&mut control).unwrap().is_none()); assert_eq!(cursor.position(),before); let before=cursor.progress();let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||cursor.step(budget.as_u64().unwrap() as usize,grant,&mut control));let after=cursor.progress();assert_eq!((allocated,released),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));if let Some(output)=step.unwrap(){break output;} };
 36 +         let output=loop { let before=cursor.position(); assert!(cursor.step(0,0,&mut control).unwrap().is_none()); assert_eq!(cursor.position(),before); let before=cursor.progress();let(step,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||cursor.step(budget.as_u64().unwrap() as usize, grant, &mut control, /* &mut RetainedAllocationEffect<'_> */));let after=cursor.progress();assert_eq!((allocated,released),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));if let Some(output)=step.unwrap(){break output;} };
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:44)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:44:46
    |
 44 | ...{ assert!(cursor.step(1,grant,&mut control).unwrap().is_none(),"the envelope outlives {stop} one-unit turns (finished at turn {t...
    |                     ^^^^---------------------- argument #4 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧬️semio/📦️packages/🦀️rust/../../🦀️.rs:274:12
    |
274 | ...fn step(&mut self,maximum_units:usize,maximum_copy_bytes:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->...
    |       ^^^^                                                                                                                    ---------------------------------------------------------------
help: provide the argument
    |
 44 -         for turn in 0..stop { assert!(cursor.step(1,grant,&mut control).unwrap().is_none(),"the envelope outlives {stop} one-unit turns (finished at turn {turn})"); }
 44 +         for turn in 0..stop { assert!(cursor.step(1, grant, &mut control, /* &mut RetainedAllocationEffect<'_> */).unwrap().is_none(),"the envelope outlives {stop} one-unit turns (finished at turn {turn})"); }
    |
```
