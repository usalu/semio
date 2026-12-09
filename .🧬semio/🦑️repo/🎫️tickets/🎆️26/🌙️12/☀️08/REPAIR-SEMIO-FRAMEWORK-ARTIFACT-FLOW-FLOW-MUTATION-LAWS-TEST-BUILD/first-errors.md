# 🩹 First Errors of `semio-framework-artifact-flow-flow-mutation-laws` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🌿️vcs/🦀️.rs:392)

```text
error[E0782]: expected a type, found a trait
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🌿️vcs/🦀️.rs:392:22
    |
392 |     let mut cursor = semio_framework_value::retirement::RetireOwned::retirement(decoded);
    |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: you can add the `dyn` keyword if you want a trait object
    |
392 |     let mut cursor = <dyn semio_framework_value::retirement::RetireOwned>::retirement(decoded);
    |                      ++++                                               +
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🌿️vcs/🦀️.rs:400)

```text
error[E0023]: this pattern has 1 field, but the corresponding tuple variant has 2 fields
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🌿️vcs/🦀️.rs:400:112
    |
400 | ...mework_value::retirement::RetirementStep::Failure(_)), "the member opener's owner cursor accepts its exact quote");
    |                                                      ^ expected 2 fields, found 1
    |
   ::: 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:131:13
    |
131 |     Failure(crate::OriginalRetirementFailure,u128),
    |             -------------------------------- ---- tuple variant has 2 fields
    |
help: use `_` to explicitly ignore each field
    |
400 |         assert!(!matches!(cursor.close_step(grant), semio_framework_value::retirement::RetirementStep::Failure(_, _)), "the member opener's owner cursor accepts its exact quote");
    |                                                                                                                 +++
help: use `..` to ignore all fields
    |
400 -         assert!(!matches!(cursor.close_step(grant), semio_framework_value::retirement::RetirementStep::Failure(_)), "the member opener's owner cursor accepts its exact quote");
400 +         assert!(!matches!(cursor.close_step(grant), semio_framework_value::retirement::RetirementStep::Failure(..)), "the member opener's owner cursor accepts its exact quote");
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:54)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:54:35
    |
 54 | ...ment.step(RetainedCloneGrant {maximum_items:0,..grant}).unwrap().progress(),RetainedCloneProgress::default());
    |         ^^^^----------------------------------------------
    |             ||
    |             |expected `usize`, found `RetainedCloneGrant`
    |             argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 54 -             assert_eq!(retirement.step(RetainedCloneGrant {maximum_items:0,..grant}).unwrap().progress(),RetainedCloneProgress::default());
 54 +             assert_eq!(retirement.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap().progress(),RetainedCloneProgress::default());
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:54)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:54:86
   |
54 | ..._items:0,..grant}).unwrap().progress(),RetainedCloneProgress::default());
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:55)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:55:71
    |
 55 | ...eq!(retirement.step(RetainedCloneGrant {maximum_capacity_bytes:grant.maximum_capacity_bytes-1,..grant}).unwrap().progress(),Reta...
    |                   ^^^^------------------------------------------------------------------------------------
    |                       ||
    |                       |expected `usize`, found `RetainedCloneGrant`
    |                       argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 55 -             if grant.maximum_capacity_bytes!=0 {assert_eq!(retirement.step(RetainedCloneGrant {maximum_capacity_bytes:grant.maximum_capacity_bytes-1,..grant}).unwrap().progress(),RetainedCloneProgress::default());}
 55 +             if grant.maximum_capacity_bytes!=0 {assert_eq!(retirement.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap().progress(),RetainedCloneProgress::default());}
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:55)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:55:160
   |
55 | ..._bytes-1,..grant}).unwrap().progress(),RetainedCloneProgress::default());}
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:56)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:56:70
    |
 56 | ...t_eq!(retirement.step(RetainedCloneGrant {maximum_release_bytes:grant.maximum_release_bytes-1,..grant}).unwrap().progress(),Reta...
    |                     ^^^^----------------------------------------------------------------------------------
    |                         ||
    |                         |expected `usize`, found `RetainedCloneGrant`
    |                         argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 56 -             if grant.maximum_release_bytes!=0 {assert_eq!(retirement.step(RetainedCloneGrant {maximum_release_bytes:grant.maximum_release_bytes-1,..grant}).unwrap().progress(),RetainedCloneProgress::default());}
 56 +             if grant.maximum_release_bytes!=0 {assert_eq!(retirement.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap().progress(),RetainedCloneProgress::default());}
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:56)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/⚖️laws/📦️packages/🦀️rust/../../../🧬️schema/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs:56:157
   |
56 | ..._bytes-1,..grant}).unwrap().progress(),RetainedCloneProgress::default());}
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```
