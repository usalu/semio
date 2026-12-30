# 🩹 First Errors of `semio-framework-value-shared-utf8` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:6)

```text
error[E0425]: cannot find type `RetainedCloneGrant` in this scope
  --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:6:42
   |
 6 | pub fn run<R>(bank:&mut EffectBank,grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
   |                                          ^^^^^^^^^^^^^^^^^^
   |
  ::: 🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../📜️clone-and-cursor-traits/🦀️.rs:11:1
   |
11 | pub trait RetainedClone: RetireOwned + Send + Sync + Sized + 'static {
   | -------------------------------------------------------------------- similarly named trait `RetainedClone` defined here
   |
help: a trait with a similar name exists
   |
 6 - pub fn run<R>(bank:&mut EffectBank,grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
 6 + pub fn run<R>(bank:&mut EffectBank,grant:RetainedClone,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
   |
help: consider importing one of these structs
   |
 2 + use crate::shared_issuance::RetainedCloneGrant;
   |
 2 + use semio_framework_value_control_contract::RetainedCloneGrant;
   |
 2 + use semio_framework_value_intrinsic::RetainedCloneGrant;
   |
 2 + use semio_framework_value_retained_clone::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 2 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:11)

```text
error[E0425]: cannot find type `RetainedCloneGrant` in this scope
  --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:11:36
   |
11 | pub fn admit(original:String,grant:RetainedCloneGrant)->RetainedWorkOutcome<(SharedUtf8,RetainedCloneProgress),(ValueError,String)>{...
   |                                    ^^^^^^^^^^^^^^^^^^
   |
  ::: 🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../📜️clone-and-cursor-traits/🦀️.rs:11:1
   |
11 | pub trait RetainedClone: RetireOwned + Send + Sync + Sized + 'static {
   | -------------------------------------------------------------------- similarly named trait `RetainedClone` defined here
   |
help: a trait with a similar name exists
   |
11 - pub fn admit(original:String,grant:RetainedCloneGrant)->RetainedWorkOutcome<(SharedUtf8,RetainedCloneProgress),(ValueError,String)>{let mut actual=None;SharedUtf8::admit(original,grant,&mut actual)}
11 + pub fn admit(original:String,grant:RetainedClone)->RetainedWorkOutcome<(SharedUtf8,RetainedCloneProgress),(ValueError,String)>{let mut actual=None;SharedUtf8::admit(original,grant,&mut actual)}
   |
help: consider importing one of these structs
   |
 2 + use crate::shared_issuance::RetainedCloneGrant;
   |
 2 + use semio_framework_value_control_contract::RetainedCloneGrant;
   |
 2 + use semio_framework_value_intrinsic::RetainedCloneGrant;
   |
 2 + use semio_framework_value_retained_clone::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 3 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:11)

```text
error[E0425]: cannot find type `RetainedCloneProgress` in this scope
  --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:11:89
   |
11 | pub fn admit(original:String,grant:RetainedCloneGrant)->RetainedWorkOutcome<(SharedUtf8,RetainedCloneProgress),(ValueError,String)>{...
   |                                                                                         ^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:7:1
   |
 7 | pub struct RetainedCloneClose {pub(super) retirement:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,driver:ManuallyDrop<sem...
   | ----------------------------- similarly named struct `RetainedCloneClose` defined here
   |
help: a struct with a similar name exists
   |
11 - pub fn admit(original:String,grant:RetainedCloneGrant)->RetainedWorkOutcome<(SharedUtf8,RetainedCloneProgress),(ValueError,String)>{let mut actual=None;SharedUtf8::admit(original,grant,&mut actual)}
11 + pub fn admit(original:String,grant:RetainedCloneGrant)->RetainedWorkOutcome<(SharedUtf8,RetainedCloneClose),(ValueError,String)>{let mut actual=None;SharedUtf8::admit(original,grant,&mut actual)}
   |
help: consider importing one of these structs
   |
 2 + use crate::shared_issuance::RetainedCloneProgress;
   |
 2 + use semio_framework_value_control_contract::RetainedCloneProgress;
   |
 2 + use semio_framework_value_intrinsic::RetainedCloneProgress;
   |
 2 + use semio_framework_value_retained_clone::RetainedCloneProgress;
   |
   = and 3 other candidates
```

## Error 4 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:11)

```text
error[E0425]: cannot find type `ValueError` in this scope
  --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/../../🧪️tests/⏱️effect/🦀️.rs:11:113
   |
11 | ...orkOutcome<(SharedUtf8,RetainedCloneProgress),(ValueError,String)>{let mut actual=None;SharedUtf8::admit(original,grant,&mut actu...
   |                                                   ^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 2 + use crate::shared_issuance::ValueError;
   |
 2 + use semio_framework_value_control_contract::ValueError;
   |
 2 + use semio_framework_value_intrinsic::ValueError;
   |
 2 + use semio_framework_value_retained_clone::ValueError;
   |
   = and 3 other candidates
```

## Error 5 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
 --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8:192
  |
8 | ...sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,...
  |                                                            ^^^^^^^^^^^^^^^^^^
  |
 ::: 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:7:1
  |
7 | pub struct RetainedCloneClose {pub(super) retirement:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,driver:ManuallyDrop<semi...
  | ----------------------------- similarly named struct `RetainedCloneClose` defined here
  |
help: a struct with a similar name exists
  |
8 -  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
8 +  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneClose{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
  |
help: consider importing one of these structs
  |
2 + use crate::shared_issuance::RetainedCloneGrant;
  |
2 + use semio_framework_value_control_contract::RetainedCloneGrant;
  |
2 + use semio_framework_value_intrinsic::RetainedCloneGrant;
  |
2 + use semio_framework_value_retained_clone::RetainedCloneGrant;
  |
  = and 3 other candidates
```

## Error 6 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8)

```text
error[E0425]: cannot find type `RetainedCloneGrant` in this scope
  --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8:585
   |
 8 | ...t mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min...
   |                                                           ^^^^^^^^^^^^^^^^^^
   |
  ::: 🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../📜️clone-and-cursor-traits/🦀️.rs:11:1
   |
11 | pub trait RetainedClone: RetireOwned + Send + Sync + Sized + 'static {
   | -------------------------------------------------------------------- similarly named trait `RetainedClone` defined here
   |
help: a trait with a similar name exists
   |
 8 -  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
 8 +  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedClone|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
   |
help: consider importing one of these structs
   |
 2 + use crate::shared_issuance::RetainedCloneGrant;
   |
 2 + use semio_framework_value_control_contract::RetainedCloneGrant;
   |
 2 + use semio_framework_value_intrinsic::RetainedCloneGrant;
   |
 2 + use semio_framework_value_retained_clone::RetainedCloneGrant;
   |
   = and 3 other candidates
```

## Error 7 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
 --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8:604
  |
8 | ...fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_by...
  |                                                            ^^^^^^^^^^^^^^^^^^
  |
 ::: 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:7:1
  |
7 | pub struct RetainedCloneClose {pub(super) retirement:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,driver:ManuallyDrop<semi...
  | ----------------------------- similarly named struct `RetainedCloneClose` defined here
  |
help: a struct with a similar name exists
  |
8 -  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
8 +  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneClose{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
  |
help: consider importing one of these structs
  |
2 + use crate::shared_issuance::RetainedCloneGrant;
  |
2 + use semio_framework_value_control_contract::RetainedCloneGrant;
  |
2 + use semio_framework_value_intrinsic::RetainedCloneGrant;
  |
2 + use semio_framework_value_retained_clone::RetainedCloneGrant;
  |
  = and 3 other candidates
```

## Error 8 (🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8)

```text
error[E0425]: cannot find type `RetainedCloneGrant` in this scope
  --> 🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🎟️admission/🧪️tests/🦀️.rs:8:893
   |
 8 | ...maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p....
   |                                                           ^^^^^^^^^^^^^^^^^^
   |
  ::: 🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../📜️clone-and-cursor-traits/🦀️.rs:11:1
   |
11 | pub trait RetainedClone: RetireOwned + Send + Sync + Sized + 'static {
   | -------------------------------------------------------------------- similarly named trait `RetainedClone` defined here
   |
help: a trait with a similar name exists
   |
 8 -  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedCloneGrant,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
 8 +  let f:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../📦️paged/🎮️append/🎟️work/📐️.json")).unwrap()["sharedUtf8"].clone();let stock=&f["stock"];let mut left=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let mut fuel=stock["fuel"].as_u64().unwrap();let g=|left:RetainedCloneGrant|RetainedCloneGrant{maximum_items:left.maximum_items.min(1),maximum_copy_bytes:left.maximum_copy_bytes.min(4096),maximum_capacity_bytes:left.maximum_capacity_bytes.min(65536),maximum_release_bytes:left.maximum_release_bytes.min(65536),maximum_depth:left.maximum_depth};let debit=|left:&mut RetainedClone,fuel:&mut u64,p:RetainedCloneProgress,w:u64|{assert!(p.fits(*left));left.maximum_items-=p.copied_items;left.maximum_copy_bytes-=p.copied_bytes;left.maximum_capacity_bytes-=p.retained_capacity_bytes;left.maximum_release_bytes-=p.released_bytes;*fuel=fuel.checked_sub(w).unwrap();};let mut input=f["text"].as_str().unwrap().to_owned();let pointer=input.as_ptr();
   |
help: consider importing one of these structs
   |
 2 + use crate::shared_issuance::RetainedCloneGrant;
   |
 2 + use semio_framework_value_control_contract::RetainedCloneGrant;
   |
 2 + use semio_framework_value_intrinsic::RetainedCloneGrant;
   |
 2 + use semio_framework_value_retained_clone::RetainedCloneGrant;
   |
   = and 3 other candidates
```
