# 🩹 First Errors of `semio-plugin-retained-command-tests` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:14:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:19)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:19:40
    |
 19 | ...wner.step(RetainedCloneGrant{maximum_items:0,..funding}).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());...
    |         ^^^^-----------------------------------------------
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
 19 -   let(step,allocation)=observe(||owner.step(RetainedCloneGrant{maximum_items:0,..funding}).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));if let Some(original)=owner.original(){assert_eq!(original,&before);}
 19 +   let(step,allocation)=observe(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));if let Some(original)=owner.original(){assert_eq!(original,&before);}
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:19)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:19:92
   |
19 | ...tems:0,..funding}).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!((allocation.requested_bytes,...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:19)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:19:129
   |
14 | ...in<T:RetireOwned+Clone+PartialEq+std::fmt::Debug>(value:T,source_bytes:usize){
   |       - expected this type parameter
...
19 | ...,allocation)=observe(||owner.step(RetainedCloneGrant{maximum_items:0,..funding}).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());a...
   |                                                                                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected type parameter `T`, found `RetainedCloneProgress`
   |
   = note: expected type parameter `T`
                      found struct `RetainedCloneProgress`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21:43
    |
 21 |    let(result,allocation)=observe(||owner.step(grant));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));ass...
    |                                           ^^^^-------
    |                                               ||
    |                                               |expected `usize`, found `RetainedCloneGrant`
    |                                               argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 21 -    let(result,allocation)=observe(||owner.step(grant));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));assert!(result.is_err()||result.unwrap().progress()==RetainedCloneProgress::default());
 21 +    let(result,allocation)=observe(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));assert!(result.is_err()||result.unwrap().progress()==RetainedCloneProgress::default());
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21)

```text
error[E0599]: no method named `is_err` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21:144
   |
21 | ...0));assert!(result.is_err()||result.unwrap().progress()==RetainedCloneProgress::default());
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21:161
   |
21 | ...t.is_err()||result.unwrap().progress()==RetainedCloneProgress::default());
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:21:182
   |
14 | ...in<T:RetireOwned+Clone+PartialEq+std::fmt::Debug>(value:T,source_bytes:usize){
   |       - expected this type parameter
...
21 | ...ult,allocation)=observe(||owner.step(grant));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));assert!(result.is_err()||result.unwrap().progress()==RetainedCloneProgress::default());
   |                                                                                                                                                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected type parameter `T`, found `RetainedCloneProgress`
   |
   = note: expected type parameter `T`
                      found struct `RetainedCloneProgress`
   = note: `RetainedCloneProgress` implements `PartialEq<{type error}>`
help: consider swapping the equality
   |
21 -    let(result,allocation)=observe(||owner.step(grant));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));assert!(result.is_err()||result.unwrap().progress()==RetainedCloneProgress::default());
21 +    let(result,allocation)=observe(||owner.step(grant));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));assert!(result.is_err()||RetainedCloneProgress::default()==result.unwrap().progress());
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:23)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🥣️companion/♻️metadata/🦀️.rs:23:40
    |
 23 |   let(step,allocation)=observe(||owner.step(funding).unwrap());let receipt=step.progress();assert!(receipt.fits(funding));assert!(!...
    |                                        ^^^^---------
    |                                            ||
    |                                            |expected `usize`, found `RetainedCloneGrant`
    |                                            argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 23 -   let(step,allocation)=observe(||owner.step(funding).unwrap());let receipt=step.progress();assert!(receipt.fits(funding));assert!(!allocation.overflowed);assert_eq!((allocation.requested_bytes,allocation.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));born+=allocation.requested_bytes;released+=allocation.released_bytes;
 23 +   let(step,allocation)=observe(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());let receipt=step.progress();assert!(receipt.fits(funding));assert!(!allocation.overflowed);assert_eq!((allocation.requested_bytes,allocation.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));born+=allocation.requested_bytes;released+=allocation.released_bytes;
    |
```
