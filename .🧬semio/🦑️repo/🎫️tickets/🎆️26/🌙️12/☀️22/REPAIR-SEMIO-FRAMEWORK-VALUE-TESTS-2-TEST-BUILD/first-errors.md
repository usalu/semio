# 🩹 First Errors of `semio-framework-value-tests-2` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-native-reservation -p semio-framework-value-native-source -p semio-framework-value-native-tree-engine -p semio-framework-value-native-record-machine -p semio-framework-value-native-list-receiver -p semio-framework-value-native-default -p semio-framework-value-native-owned -p semio-framework-value-native-storage -p semio-framework-value-native-shared-engine -p semio-framework-value-native-owned-try-map -p semio-framework-value-native-schema-engine -p semio-framework-value-native-schema -p semio-framework-value-native-receiving-contract -p semio-framework-value-native-receiver-protocol -p semio-framework-value-native-receiving-original -p semio-framework-value-native-decoding-continuation -p semio-framework-value-testing-presence-retirement -p semio-framework-value-testing-allocator -p semio-framework-value-testing-effect-bank -p semio-framework-value-testing-admission -p semio-framework-value-tests -p semio-framework-value-tests-2 -p semio-framework-value-tests-3 -p semio-framework-value-native-dynamic-clone`

## Error 1 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../../♻️retirement/🧬️contract/🧪️tests/parts.rs:7)

```text
error[E0432]: unresolved import `semio_framework_value_testing_effect_bank`
 --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../../♻️retirement/🧬️contract/🧪️tests/parts.rs:7:5
  |
7 | use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_testing_effect_bank`
  |
help: there is a crate or module with a similar name
  |
7 - use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
7 + use semio_framework_value_testing_allocator::{EffectBank,Wallet};
  |
```

## Error 2 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7:728
    |
  7 | ...rement_allocations(||owner.step(RetainedCloneGrant{maximum_release_bytes:release-1,..g}));assert_eq!(result.unwrap().progress(),...
    |                               ^^^^---------------------------------------------------------
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut semio_framework_value::RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:192:12
    |
192 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
  7 - fn close<T:RetireOwned>(value:T){use crate::retirement::controlled::ControlledRetirement;let mut owner=ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("{error}"));let mut release_denied=false;for _ in 0..1_000_000{if owner.terminal_is_empty(){assert!(release_denied);return;}let copy=owner.next_copy_byte_demand().unwrap();let release=owner.next_release_byte_demand().unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(if copy>0{copy}else{release}).unwrap(),maximum_release_bytes:release,maximum_depth:owner.next_depth_demand().unwrap()};if release>0&&!release_denied{let(result,heap)=crate::observe_retirement_allocations(||owner.step(RetainedCloneGrant{maximum_release_bytes:release-1,..g}));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));release_denied=true;}let(step,heap)=crate::observe_retirement_allocations(||owner.step(g).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}panic!("numeric original owners did not close");}
  7 + fn close<T:RetireOwned>(value:T){use crate::retirement::controlled::ControlledRetirement;let mut owner=ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("{error}"));let mut release_denied=false;for _ in 0..1_000_000{if owner.terminal_is_empty(){assert!(release_denied);return;}let copy=owner.next_copy_byte_demand().unwrap();let release=owner.next_release_byte_demand().unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(if copy>0{copy}else{release}).unwrap(),maximum_release_bytes:release,maximum_depth:owner.next_depth_demand().unwrap()};if release>0&&!release_denied{let(result,heap)=crate::observe_retirement_allocations(||owner.step(/* usize */, /* &mut semio_framework_value::RetainedAllocationEffect<'_> */));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));release_denied=true;}let(step,heap)=crate::observe_retirement_allocations(||owner.step(g).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}panic!("numeric original owners did not close");}
    |
```

## Error 3 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7)

```text
error[E0599]: no method named `unwrap` found for enum `semio_framework_value::RetainedWorkPoll<T, E>` in the current scope
 --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7:809
  |
7 | ...;assert_eq!(result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));release_denied=true;}let(step,heap)=crate::obser...
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  |
  = note: the full name for the type has been written to '.cache/b/r/m/u/l/p8e93c/debug/build/semio-framework-value-tests-2/d0515f473c68fa1e/out/semio_framework_value_tests_2-d0515f473c68fa1e.long-type-6282307399053213990.txt'
  = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7:954
    |
  7 | ...ations(||owner.step(g).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}pani...
    |                   ^^^^---
    |                       ||
    |                       |expected `usize`, found `RetainedCloneGrant`
    |                       argument #2 of type `&mut semio_framework_value::RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:192:12
    |
192 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
  7 - fn close<T:RetireOwned>(value:T){use crate::retirement::controlled::ControlledRetirement;let mut owner=ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("{error}"));let mut release_denied=false;for _ in 0..1_000_000{if owner.terminal_is_empty(){assert!(release_denied);return;}let copy=owner.next_copy_byte_demand().unwrap();let release=owner.next_release_byte_demand().unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(if copy>0{copy}else{release}).unwrap(),maximum_release_bytes:release,maximum_depth:owner.next_depth_demand().unwrap()};if release>0&&!release_denied{let(result,heap)=crate::observe_retirement_allocations(||owner.step(RetainedCloneGrant{maximum_release_bytes:release-1,..g}));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));release_denied=true;}let(step,heap)=crate::observe_retirement_allocations(||owner.step(g).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}panic!("numeric original owners did not close");}
  7 + fn close<T:RetireOwned>(value:T){use crate::retirement::controlled::ControlledRetirement;let mut owner=ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("{error}"));let mut release_denied=false;for _ in 0..1_000_000{if owner.terminal_is_empty(){assert!(release_denied);return;}let copy=owner.next_copy_byte_demand().unwrap();let release=owner.next_release_byte_demand().unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(if copy>0{copy}else{release}).unwrap(),maximum_release_bytes:release,maximum_depth:owner.next_depth_demand().unwrap()};if release>0&&!release_denied{let(result,heap)=crate::observe_retirement_allocations(||owner.step(RetainedCloneGrant{maximum_release_bytes:release-1,..g}));assert_eq!(result.unwrap().progress(),Default::default());assert_eq!(heap,(0,0));release_denied=true;}let(step,heap)=crate::observe_retirement_allocations(||owner.step(/* usize */, /* &mut semio_framework_value::RetainedAllocationEffect<'_> */).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}panic!("numeric original owners did not close");}
    |
```

## Error 5 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7)

```text
error[E0599]: no method named `unwrap` found for enum `semio_framework_value::RetainedWorkPoll<T, E>` in the current scope
 --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:7:962
  |
7 | ...ns(||owner.step(g).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}panic!("nu...
  |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  |
  = note: the full name for the type has been written to '.cache/b/r/m/u/l/p8e93c/debug/build/semio-framework-value-tests-2/d0515f473c68fa1e/out/semio_framework_value_tests_2-d0515f473c68fa1e.long-type-6282307399053213990.txt'
  = note: consider using `--verbose` to print the full type name to the console
```

## Error 6 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:11)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:11:454
   |
11 | ...sor.advance(&mut index,1,&mut work);(result,work.receipt())});assert!(!result.unwrap());assert_eq!(receipt,Default::default());as...
   |        ^^^^^^^------------------------ argument #4 of type `&mut semio_framework_value::RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🔨️modules/🌱️value/📦️packages/🦀️rust/../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🦀️.rs:36:9
   |
36 |  pub fn advance(&mut self,index:&mut NumericIndex<K,V>,items:usize,work:&mut RetainedWorkLedger,effect:&mut crate::RetainedAllocatio...
   |         ^^^^^^^
help: provide the argument
   |
11 -   for turn in 0..100_000{let d=cursor.next_work_demand();let g=grant(d);for axis in 0..4{let mut under=g;let field=match axis{0=>&mut under.maximum_items,1=>&mut under.maximum_copy_bytes,2=>&mut under.maximum_capacity_bytes,_=>&mut under.maximum_depth};if *field==0||denied[axis]{continue;}*field-=1;let before=index.len();let((result,receipt),heap)=crate::observe_retirement_allocations(||{let mut work=RetainedWorkLedger::new(under);let result=cursor.advance(&mut index,1,&mut work);(result,work.receipt())});assert!(!result.unwrap());assert_eq!(receipt,Default::default());assert_eq!(heap,(0,0));assert_eq!(before,index.len());assert_eq!(cursor.last_turn_work(),0);denied[axis]=true;}
11 +   for turn in 0..100_000{let d=cursor.next_work_demand();let g=grant(d);for axis in 0..4{let mut under=g;let field=match axis{0=>&mut under.maximum_items,1=>&mut under.maximum_copy_bytes,2=>&mut under.maximum_capacity_bytes,_=>&mut under.maximum_depth};if *field==0||denied[axis]{continue;}*field-=1;let before=index.len();let((result,receipt),heap)=crate::observe_retirement_allocations(||{let mut work=RetainedWorkLedger::new(under);let result=cursor.advance(&mut index, 1, &mut work, /* &mut semio_framework_value::RetainedAllocationEffect<'_> */);(result,work.receipt())});assert!(!result.unwrap());assert_eq!(receipt,Default::default());assert_eq!(heap,(0,0));assert_eq!(before,index.len());assert_eq!(cursor.last_turn_work(),0);denied[axis]=true;}
   |
```

## Error 7 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:12)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:12:134
   |
12 | ...sor.advance(&mut index,1,&mut work).unwrap();let receipt=work.receipt();if receipt.copied_items>0{let before=index.len();assert!(...
   |        ^^^^^^^------------------------ argument #4 of type `&mut semio_framework_value::RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🔨️modules/🌱️value/📦️packages/🦀️rust/../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🦀️.rs:36:9
   |
36 |  pub fn advance(&mut self,index:&mut NumericIndex<K,V>,items:usize,work:&mut RetainedWorkLedger,effect:&mut crate::RetainedAllocatio...
   |         ^^^^^^^
help: provide the argument
   |
12 -    let((complete,receipt),heap)=crate::observe_retirement_allocations(||{let mut work=RetainedWorkLedger::new(g);let complete=cursor.advance(&mut index,1,&mut work).unwrap();let receipt=work.receipt();if receipt.copied_items>0{let before=index.len();assert!(!cursor.advance(&mut index,1,&mut work).unwrap()||complete);assert_eq!(index.len(),before);} (complete,receipt)});assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(receipt.fits(g));if complete{if let Some(old)=cursor.take_previous(){previous.push(old);}break;}assert!(turn<99_999);
12 +    let((complete,receipt),heap)=crate::observe_retirement_allocations(||{let mut work=RetainedWorkLedger::new(g);let complete=cursor.advance(&mut index, 1, &mut work, /* &mut semio_framework_value::RetainedAllocationEffect<'_> */).unwrap();let receipt=work.receipt();if receipt.copied_items>0{let before=index.len();assert!(!cursor.advance(&mut index,1,&mut work).unwrap()||complete);assert_eq!(index.len(),before);} (complete,receipt)});assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(receipt.fits(g));if complete{if let Some(old)=cursor.take_previous(){previous.push(old);}break;}assert!(turn<99_999);
   |
```

## Error 8 (🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:12)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
  --> 🔨️modules/🌱️value/🧪️tests/🪜️companion-2/📦️packages/🦀️rust/../../../🥣️companion/🧮️numeric-scratch/../../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🧪️tests/🦀️.rs:12:267
   |
12 | ...sor.advance(&mut index,1,&mut work).unwrap()||complete);assert_eq!(index.len(),before);} (complete,receipt)});assert_eq!(heap,(re...
   |        ^^^^^^^------------------------ argument #4 of type `&mut semio_framework_value::RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🔨️modules/🌱️value/📦️packages/🦀️rust/../../🗂️ordered/🔢️numeric/🧮️scratch/🎟️work/🦀️.rs:36:9
   |
36 |  pub fn advance(&mut self,index:&mut NumericIndex<K,V>,items:usize,work:&mut RetainedWorkLedger,effect:&mut crate::RetainedAllocatio...
   |         ^^^^^^^
help: provide the argument
   |
12 -    let((complete,receipt),heap)=crate::observe_retirement_allocations(||{let mut work=RetainedWorkLedger::new(g);let complete=cursor.advance(&mut index,1,&mut work).unwrap();let receipt=work.receipt();if receipt.copied_items>0{let before=index.len();assert!(!cursor.advance(&mut index,1,&mut work).unwrap()||complete);assert_eq!(index.len(),before);} (complete,receipt)});assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(receipt.fits(g));if complete{if let Some(old)=cursor.take_previous(){previous.push(old);}break;}assert!(turn<99_999);
12 +    let((complete,receipt),heap)=crate::observe_retirement_allocations(||{let mut work=RetainedWorkLedger::new(g);let complete=cursor.advance(&mut index,1,&mut work).unwrap();let receipt=work.receipt();if receipt.copied_items>0{let before=index.len();assert!(!cursor.advance(&mut index, 1, &mut work, /* &mut semio_framework_value::RetainedAllocationEffect<'_> */).unwrap()||complete);assert_eq!(index.len(),before);} (complete,receipt)});assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));assert!(receipt.fits(g));if complete{if let Some(old)=cursor.take_previous(){previous.push(old);}break;}assert!(turn<99_999);
   |
```
