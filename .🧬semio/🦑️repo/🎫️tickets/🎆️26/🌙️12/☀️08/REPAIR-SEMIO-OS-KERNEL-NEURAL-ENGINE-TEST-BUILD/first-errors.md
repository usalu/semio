# 🩹 First Errors of `semio-os-kernel-neural-engine` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:31:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:21)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:21:29
    |
 21 |         assert_eq!(retained.step(RetainedCloneGrant {maximum_items:0,..grant}).unwrap().progress().copied_items,0);
    |                             ^^^^----------------------------------------------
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
 21 -         assert_eq!(retained.step(RetainedCloneGrant {maximum_items:0,..grant}).unwrap().progress().copied_items,0);
 21 +         assert_eq!(retained.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap().progress().copied_items,0);
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:21)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:21:80
   |
21 |         assert_eq!(retained.step(RetainedCloneGrant {maximum_items:0,..grant}).unwrap().progress().copied_items,0);
   |                                                                                ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:22)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:22:31
    |
 22 | ...   let progress=retained.step(grant).unwrap().progress();assert!(progress.copied_items<=units);assert!(progress.copied_bytes<=by...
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
 22 -         let progress=retained.step(grant).unwrap().progress();assert!(progress.copied_items<=units);assert!(progress.copied_bytes<=bytes);assert!(progress.released_bytes<=grant.maximum_release_bytes);released+=progress.released_bytes;
 22 +         let progress=retained.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap().progress();assert!(progress.copied_items<=units);assert!(progress.copied_bytes<=bytes);assert!(progress.released_bytes<=grant.maximum_release_bytes);released+=progress.released_bytes;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:22)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:22:43
   |
22 | ...tained.step(grant).unwrap().progress();assert!(progress.copied_items<=units);assert!(progress.copied_bytes<=bytes);assert!(progre...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:34)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:34:103
    |
 34 | ...bserve_ownership(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacit...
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
 34 -         let (step,born,freed)=semio_os_kernel_neural_engine_model::testkit::observe_ownership(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),(born,freed));
 34 +         let (step,born,freed)=semio_os_kernel_neural_engine_model::testkit::observe_ownership(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),(born,freed));
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:34)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🚦️owned-control-laws/🦀️.rs:34:115
   |
34 | ...|owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progre...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🚦️owned-controls/🦀️.rs:16)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🚦️owned-controls/🦀️.rs:16:103
    |
 16 | ...rve_ownership(||owner.close_step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capa...
    |                          ^^^^^^^^^^-------
    |                                    ||
    |                                    |expected `usize`, found `RetainedCloneGrant`
    |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧱️model/📦️packages/🦀️rust/../../../🧵️retirement/🦀️.rs:474:12
    |
474 |     pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
    |            ^^^^^^^^^^
help: provide the argument
    |
 16 -         let (step,born,freed)=semio_os_kernel_neural_engine_model::testkit::observe_ownership(||owner.close_step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),(born,freed));
 16 +         let (step,born,freed)=semio_os_kernel_neural_engine_model::testkit::observe_ownership(||owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),(born,freed));
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🚦️owned-controls/🦀️.rs:16)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🚦️owned-controls/🦀️.rs:16:121
   |
16 | ....close_step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progre...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```
