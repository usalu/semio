# 🩹 First Errors of `semio-os-store-one-item-publication` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:21:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-engine -p semio-os-store-engine-derived -p semio-os-store-engine-stage -p semio-os-store-engine-close -p semio-os-store-engine-core -p semio-os-store-engine-bundle -p semio-os-store-envelope -p semio-os-store-config -p semio-os-store-projection -p semio-os-store-one-item -p semio-os-store-one-item-publication -p semio-os-store-initialization-runtime -p semio-os-store-engine-owners -p semio-os-store-initialization-replay -p semio-os-store-presence -p semio-os-presence-native-snapshot -p semio-os-store-mutation-report -p semio-os-store-ledger -p semio-os-store-message-ledger -p semio-os-store-space -p semio-os-store-space-history -p semio-os-store-codec-factory -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:7)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:7:15
   |
 7 |     let actor=semio_framework_value::SharedUtf8::admit("actor".to_string(),grant()).result.unwrap_or_else(|_|panic!("funded original...
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------- argument #3 of type `&mut std::option::Option<usize>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:24:12
   |
24 |     pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedClone...
   |            ^^^^^
help: provide the argument
   |
 7 -     let actor=semio_framework_value::SharedUtf8::admit("actor".to_string(),grant()).result.unwrap_or_else(|_|panic!("funded original actor")).0;
 7 +     let actor=semio_framework_value::SharedUtf8::admit("actor".to_string(), grant(), /* &mut std::option::Option<usize> */).result.unwrap_or_else(|_|panic!("funded original actor")).0;
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:10)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:10:189
   |
10 | ...sages.ready(){messages.advance(grant()).unwrap();}prepared.record_outcome_messages(messages);prepared
   |                                            ^^^^^^ method not found in `RetainedWorkOutcome`
   |
help: one of the expressions' fields has a method of the same name
   |
10 |     let mut messages=protocol::MutationMessagePublication::new(vec![semio_os_spr::MutationMessage::warning("NOTICE","original warning")]);while !messages.ready(){messages.advance(grant()).result.unwrap();}prepared.record_outcome_messages(messages);prepared
   |                                                                                                                                                                                             +++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:13)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:13:851
   |
13 | ...ad(||artifact_retirement_box_close_step(&mut owner,exact).result.unwrap());assert!(step.progress().fits(exact));assert_eq!((heap....
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------
   |                                           |           |
   |                                           |           expected `usize`, found `RetainedCloneGrant`
   |                                           argument #3 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust/../../../🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs:29:8
   |
29 | pub fn box_close_step(slot:&mut Option<Retired>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
   |        ^^^^^^^^^^^^^^
help: provide the argument
   |
13 - fn retire(prepared:ArtifactStoreOneItemPrepared<String,String>){let mutations:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(OwnedValueRetirementFactory::<String>::default());let snapshots:Arc<dyn SnapshotRetirementFactory<String>>=Arc::new(SharedValueRetirementFactory::<String>::default());let(owner,_)=prepared.admit_retirement(mutations,snapshots,grant()).unwrap_or_else(|_|panic!("funded original candidate retirement"));let mut owner=Some(owner);for turn in 0..100000{if owner.is_none(){return;}let demand=artifact_retirement_box_demands(owner.as_ref().unwrap(),0).unwrap();let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,heap)=observe_heap_allocations_on_this_thread(||artifact_retirement_box_close_step(&mut owner,exact).result.unwrap());assert!(step.progress().fits(exact));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(turn<99999);}}
13 + fn retire(prepared:ArtifactStoreOneItemPrepared<String,String>){let mutations:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(OwnedValueRetirementFactory::<String>::default());let snapshots:Arc<dyn SnapshotRetirementFactory<String>>=Arc::new(SharedValueRetirementFactory::<String>::default());let(owner,_)=prepared.admit_retirement(mutations,snapshots,grant()).unwrap_or_else(|_|panic!("funded original candidate retirement"));let mut owner=Some(owner);for turn in 0..100000{if owner.is_none(){return;}let demand=artifact_retirement_box_demands(owner.as_ref().unwrap(),0).unwrap();let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,heap)=observe_heap_allocations_on_this_thread(||artifact_retirement_box_close_step(&mut owner, /* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap());assert!(step.progress().fits(exact));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(turn<99999);}}
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:13)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../../📦️prepared/🔗️binding/🧪️tests/🦀️.rs:13:904
   |
13 | ...|artifact_retirement_box_close_step(&mut owner,exact).result.unwrap());assert!(step.progress().fits(exact));assert_eq!((heap.requ...
   |                                                          ^^^^^^ unknown field
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:14)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:14:65
   |
14 |         while !publication.ready() { publication.advance(grant).unwrap(); }
   |                                                                 ^^^^^^ method not found in `RetainedWorkOutcome`
   |
help: one of the expressions' fields has a method of the same name
   |
14 |         while !publication.ready() { publication.advance(grant).result.unwrap(); }
   |                                                                 +++++++
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:22)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:22:126
    |
 22 | ...hread(|| stage.advance(case["editId"].as_str().unwrap(), RetainedCloneGrant { maximum_items: 0, ..grant }).unwrap());
    |                   -------                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                   |
    |                   arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🦀️.rs:100:12
    |
100 |     pub fn advance(&mut self, edit_id: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    |            ^^^^^^^                           -----------------------------------------
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:24)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:24:123
    |
 24 | ...age.advance(case["editId"].as_str().unwrap(), grant).unwrap());
    |        -------                                   ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |        |
    |        arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🦀️.rs:100:12
    |
100 |     pub fn advance(&mut self, edit_id: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    |            ^^^^^^^                           -----------------------------------------
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:43)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🧪️tests/🦀️.rs:43:92
    |
 43 |             let (step, heap) = observe_heap_allocations_on_this_thread(|| stage.close_step(grant).unwrap());
    |                                                                                 ---------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                                                                                 |
    |                                                                                 arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/../../../📨️diagnostics/🦀️.rs:223:12
    |
223 |     pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    |            ^^^^^^^^^^            -----------------------------------------
```
