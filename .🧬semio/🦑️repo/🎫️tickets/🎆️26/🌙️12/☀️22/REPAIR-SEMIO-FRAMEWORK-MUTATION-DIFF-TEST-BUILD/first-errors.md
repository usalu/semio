# 🩹 First Errors of `semio-framework-mutation-diff` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-mesh-component-references -p semio-framework-mesh-model -p semio-framework-mesh-engine -p semio-framework-filesystem-workspace -p semio-framework-source-projection -p semio-framework-intrinsic-size -p semio-framework-geometry-primitives -p semio-framework-geometry-vector -p semio-framework-geometry-bulge -p semio-framework-geometry -p semio-framework-geometry-solids -p semio-framework-geometry-skeleton -p semio-framework-compiler -p semio-framework-replication-conflict -p semio-framework-replication-codec -p semio-framework-replication-error -p semio-framework-replication-ids -p semio-framework-replication-edit -p semio-framework-replication-mutation -p semio-framework-replication-mutation-messages -p semio-framework-replication-mutation-messages-tests -p semio-framework-mutation-diff -p semio-framework-replication-retained-diagnostic -p semio-framework-replication-retained-span`

## Error 1 (🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:12)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:12:59
    |
 12 | ...ent_allocations(||owner.step(denied));match step{Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>assert_eq!...
    |                            ^^^^--------
    |                                ||
    |                                |expected `usize`, found `RetainedCloneGrant`
    |                                argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:192:12
    |
192 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 12 -    let (step,heap)=observe_retirement_allocations(||owner.step(denied));match step{Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>assert_eq!(error.kind,ValueRefusalKind::DepthLimit)}assert_eq!(heap,(0,0));
 12 +    let (step,heap)=observe_retirement_allocations(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */));match step{Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>assert_eq!(error.kind,ValueRefusalKind::DepthLimit)}assert_eq!(heap,(0,0));
    |
```

## Error 2 (🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:12)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:12:84
   |
12 | ...p(denied));match step{Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>assert_eq!(error.kind,ValueRefusalKind...
   |                     ---- ^^^^^^^^ expected `RetainedWorkPoll<RetainedCloneStep, _>`, found `Result<_, _>`
   |                     |
   |                     this expression has type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   |
   = note: expected enum `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
              found enum `Result<_, _>`
```

## Error 3 (🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:12)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:12:141
   |
12 | ...er.step(denied));match step{Ok(step)=>assert_eq!(step.progress(),Default::default()),Err(error)=>assert_eq!(error.kind,ValueRefus...
   |                           ----                                                          ^^^^^^^^^^ expected `RetainedWorkPoll<RetainedCloneStep, _>`, found `Result<_, _>`
   |                           |
   |                           this expression has type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   |
   = note: expected enum `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
              found enum `Result<_, _>`
```

## Error 4 (🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:14)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:14:58
    |
 14 | ...ment_allocations(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_ca...
    |                             ^^^^-------
    |                                 ||
    |                                 |expected `usize`, found `RetainedCloneGrant`
    |                                 argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:192:12
    |
192 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 14 -   let (step,heap)=observe_retirement_allocations(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=heap.0;releases+=heap.1;turns+=1;
 14 +   let (step,heap)=observe_retirement_allocations(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=heap.0;releases+=heap.1;turns+=1;
    |
```

## Error 5 (🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:14)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../../🚫️error/♻️retirement/🧪️tests/🦀️.rs:14:70
   |
14 | ...|owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.p...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 6 (🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:27)

```text
error[E0599]: no associated function or constant named `admit_owned` found for struct `RetainedCloneSource<T, A>` in the current scope
   --> 🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:27:112
    |
 27 | ...=RetainedCloneSource::admit_owned(73i64,(),RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:RetainedCloneSource::<i64>::con...
    |                          ^^^^^^^^^^^ associated function or constant not found in `RetainedCloneSource<_, _>`
    |
help: there is an associated function `admission_owned` with a similar name
   --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:199:2
    |
199 |  pub fn admission_owned<B:RetireOwned>(owner:A,authority:B)->RetainedCloneSourceAdmission<A,A,B>{RetainedCloneSourceAdmission::new(...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
