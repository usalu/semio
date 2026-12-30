# 🩹 First Errors of `semio-framework-value-equality` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/effect.rs:2)

```text
error[E0432]: unresolved import `crate::ValueEqualityStep`
 --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/effect.rs:2:142
  |
2 | ...t,RetainedWorkOutcome,RetainedWorkPoll,ValueEqualityStep,ValueError};
  |                                           ^^^^^^^^^^^^^^^^^ no `ValueEqualityStep` in the root
```

## Error 2 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../📋️sequence/🦀️.rs:11)

```text
error[E0599]: no associated function or constant named `advance` found for struct `sequence::RetainedSequenceEquality<u8>` in the current scope
  --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../📋️sequence/🦀️.rs:11:680
   |
 3 | semio_framework_value_native_slice_equality::native_equality_sequence!();
   | ------------------------------------------------------------------------ associated function or constant `advance` not found for this struct
...
11 |    let left:Vec<u8>=row["left"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let right:Vec<u8>=row["right"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let mut c=RetainedSequenceEquality::<u8>::new();let body=row["payloadBodyBytes"].as_u64().unwrap()as usize;let work=row["maximumWork"].as_u64().unwrap();let d=c.demand(body,work).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut actual=None;assert_eq!(crate::eff::with_effect(g,work,&mut actual,|effect|RetainedSequenceEquality::<u8>::advance(&m...
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        ^^^^^^^ associated function or constant not found in `sequence::RetainedSequenceEquality<u8>`
   |
note: if you're trying to build a new `sequence::RetainedSequenceEquality<u8>`, consider using `sequence::RetainedSequenceEquality::<T>::new` which returns `sequence::RetainedSequenceEquality<_>`
  --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../📋️sequence/🦀️.rs:3:1
   |
 3 | semio_framework_value_native_slice_equality::native_equality_sequence!();
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following trait defines an item `advance`, perhaps you need to implement it:
           candidate #1: `semio_framework_value_retained_clone::record::RetainedRecordDrive`
   = note: this error originates in the macro `semio_framework_value_native_slice_equality::native_equality_sequence` (in Nightly builds, run with -Z macro-backtrace for more info)
help: there is a method `advance_into` with a similar name
   |
11 |    let left:Vec<u8>=row["left"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let right:Vec<u8>=row["right"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let mut c=RetainedSequenceEquality::<u8>::new();let body=row["payloadBodyBytes"].as_u64().unwrap()as usize;let work=row["maximumWork"].as_u64().unwrap();let d=c.demand(body,work).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut actual=None;assert_eq!(crate::eff::with_effect(g,work,&mut actual,|effect|RetainedSequenceEquality::<u8>::advance_into(&mut c,&left,&right,body,work,effect)).work,3);assert!(actual.is_none());assert_eq!(c.demand(body,work).unwrap(),RetirementDemand::default());assert_eq!(c.work_demand(body,work).unwrap(),row["work"].as_u64().unwrap());c.begin_close();while !c.terminal_is_empty(){let d=c.close_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};crate::eff::close_cursor::<Vec<u8>,_>(&mut c,g).result.unwrap();}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               +++++
```

## Error 3 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../📋️sequence/🦀️.rs:11)

```text
error[E0599]: no method named `begin_close` found for struct `sequence::RetainedSequenceEquality<u8>` in the current scope
  --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../📋️sequence/🦀️.rs:11:908
   |
 3 | semio_framework_value_native_slice_equality::native_equality_sequence!();
   | ------------------------------------------------------------------------ method `begin_close` not found for this struct
...
11 |    let left:Vec<u8>=row["left"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let right:Vec<u8>=row["right"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let mut c=RetainedSequenceEquality::<u8>::new();let body=row["payloadBodyBytes"].as_u64().unwrap()as usize;let work=row["maximumWork"].as_u64().unwrap();let d=c.demand(body,work).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut actual=None;assert_eq!(crate::eff::with_effect(g,work,&mut actual,|effect|RetainedSequenceEquality::<u8>::advance(&mut c,&left,&right,body,work,effect)).work,3);assert!(actual.is_none());assert_eq!(c.demand(body,work).unwrap(),RetirementDemand::default());assert_eq!(c.work_demand(body,work).unwrap(),row["work"].as_u64().unwrap());c.begin_close();...
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            ^^^^^^^^^^^
   |
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following trait defines an item `begin_close`, perhaps you need to implement it:
           candidate #1: `semio_framework_value_retained_clone::record::RetainedRecordDrive`
help: there is a method `begin_close_into` with a similar name, but with different arguments
  --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🦀️.rs:50:2
   |
50 |  fn begin_close_into<'r>(&mut self,effect:&mut...rate::OriginalRetirementFailure>,ValueError>;
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: one of the expressions' fields has a method of the same name
   |
11 |    let left:Vec<u8>=row["left"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let right:Vec<u8>=row["right"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let mut c=RetainedSequenceEquality::<u8>::new();let body=row["payloadBodyBytes"].as_u64().unwrap()as usize;let work=row["maximumWork"].as_u64().unwrap();let d=c.demand(body,work).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut actual=None;assert_eq!(crate::eff::with_effect(g,work,&mut actual,|effect|RetainedSequenceEquality::<u8>::advance(&mut c,&left,&right,body,work,effect)).work,3);assert!(actual.is_none());assert_eq!(c.demand(body,work).unwrap(),RetirementDemand::default());assert_eq!(c.work_demand(body,work).unwrap(),row["work"].as_u64().unwrap());c.state.inspection.begin_close();while !c.terminal_is_empty(){let d=c.close_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};crate::eff::close_cursor::<Vec<u8>,_>(&mut c,g).result.unwrap();}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            +++++++++++++++++
help: one of the expressions' fields has a method of the same name
   |
11 |    let left:Vec<u8>=row["left"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let right:Vec<u8>=row["right"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();let mut c=RetainedSequenceEquality::<u8>::new();let body=row["payloadBodyBytes"].as_u64().unwrap()as usize;let work=row["maximumWork"].as_u64().unwrap();let d=c.demand(body,work).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut actual=None;assert_eq!(crate::eff::with_effect(g,work,&mut actual,|effect|RetainedSequenceEquality::<u8>::advance(&mut c,&left,&right,body,work,effect)).wo
```

## Error 4 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:18)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:18:67
   |
18 | ...)=="ready"{admission.take_output(&mut output,grant(RetirementDemand{depth:1,..Default::default()})).result.unwrap();break}
   |                         -----------             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                         |
   |                         arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:82:9
   |
82 |  pub fn take_output(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut crate::RetainedAllocationEffect<'_>)->Retaine...
   |         ^^^^^^^^^^^
```

## Error 5 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:23)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:23:426
    |
 23 | ...ct(g,1<<40,&mut None,|effect|source.close_step(effect))).result.unwrap());assert!(step.progress().fits(g));assert_eq!(heap,(step...
    |                                        ^^^^^^^^^^ ------ argument #1 of type `usize` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:105:9
    |
105 |  pub fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let grant=e...
    |         ^^^^^^^^^^
help: provide the argument
    |
 23 | fn close_source<T:RetireOwned+Sync+'static>(source:&mut RetainedCloneSource<T>){let mut work=close_work_policy::Work::new();while !source.terminal_is_empty(){let d=source.next_close_demand(4096).unwrap();assert!(d.copy_bytes<=4096);let g=RetainedCloneGrant{maximum_copy_bytes:4096,..grant(d)};let(step,heap)=crate::observe_retirement_allocations(||crate::eff::settled(crate::eff::with_effect(g,1<<40,&mut None,|effect|source.close_step(/* usize */, effect))).result.unwrap());assert!(step.progress().fits(g));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));work.observe(step.progress()==Default::default()&&!source.terminal_is_empty()&&source.next_close_demand(4096).unwrap()==d);}}
    |                                                                                                                                                                                                                                                                                                                                                                                                                                                     ++++++++++++
```

## Error 6 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:24)

```text
error[E0599]: no method named `begin_close` found for mutable reference `&mut retained_equality::RetainedEqualityOwner<T>` in the current scope
   --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:24:111
    |
 24 | fn close<T:RetainedEquality>(mut owner:&mut RetainedEqualityOwner<T>,mut born:usize,mut released:usize){owner.begin_close();let mut...
    |                                                                                                               ^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is implemented and in scope
    = note: the following trait defines an item `begin_close`, perhaps you need to implement it:
            candidate #1: `semio_framework_value_retained_clone::record::RetainedRecordDrive`
help: there is a method `begin_close_into` with a similar name, but with different arguments
   --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🦀️.rs:176:2
    |
176 |  pub fn begin_close_into<'r>(&mut self,effect...rate::OriginalRetirementFailure>,ValueError>{if...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 7 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28)

```text
error[E0599]: no method named `result` found for struct `retained_equality::RetainedEqualityOwner<T>` in the current scope
   --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28:28
    |
 28 |  for _ in 0..1000{if owner.result().is_some(){break}let body=257;let maximum=4096;let d=owner.demand(body,maximum).unwrap();let quo...
    |                            ^^^^^^ method not found in `retained_equality::RetainedEqualityOwner<Node>`
    |
   ::: 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🦀️.rs:147:1
    |
147 | pub struct RetainedEqualityOwner<T:RetainedEquality>{cursor:std::mem::ManuallyDrop<Option<T::Equality>>,left:std::mem::ManuallyDrop...
    | ---------------------------------------------------- method `result` not found for this struct
```

## Error 8 (🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28)

```text
error[E0061]: this method takes 4 arguments but 2 arguments were supplied
   --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:28:95
    |
 28 | ...owner.demand(body,maximum).unwrap();let quoted=owner.work_demand(body,maximum).unwrap();let g=grant(d);let(denied,heap)=crate::o...
    |          ^^^^^^ ------------ two arguments of type `RetainedCloneRef<'_, Node>` and `RetainedCloneRef<'_, Node>` are missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🦀️.rs:163:9
    |
163 |  pub fn demand(&self,left:RetainedCloneRef<'_,T>,right:RetainedCloneRef<'_,T>,body:usize,maximum_work_units:u64)->Result<Retirement...
    |         ^^^^^^       --------------------------- ----------------------------
help: provide the arguments
    |
 28 -  for _ in 0..1000{if owner.result().is_some(){break}let body=257;let maximum=4096;let d=owner.demand(body,maximum).unwrap();let quoted=owner.work_demand(body,maximum).unwrap();let g=grant(d);let(denied,heap)=crate::observe_retirement_allocations(||{let mut actual=None;crate::eff::adv_owner(&mut owner,original.borrow(),original.borrow(),body,0,g,&mut actual)});assert_eq!(denied.work,0);assert_eq!(heap,(0,0));let(turn,heap)=crate::observe_retirement_allocations(||{let mut actual=None;crate::eff::adv_owner(&mut owner,original.borrow(),original.borrow(),body,maximum,g,&mut actual)});assert!(turn.work<=u128::from(quoted));let step=turn.result.unwrap();assert!(step.progress.fits(g));assert_eq!(heap,(step.progress.retained_capacity_bytes,step.progress.released_bytes));born+=heap.0;released+=heap.1;}
 28 +  for _ in 0..1000{if owner.result().is_some(){break}let body=257;let maximum=4096;let d=owner.demand(/* RetainedCloneRef<'_, Node> */, /* RetainedCloneRef<'_, Node> */, body, maximum).unwrap();let quoted=owner.work_demand(body,maximum).unwrap();let g=grant(d);let(denied,heap)=crate::observe_retirement_allocations(||{let mut actual=None;crate::eff::adv_owner(&mut owner,original.borrow(),original.borrow(),body,0,g,&mut actual)});assert_eq!(denied.work,0);assert_eq!(heap,(0,0));let(turn,heap)=crate::observe_retirement_allocations(||{let mut actual=None;crate::eff::adv_owner(&mut owner,original.borrow(),original.borrow(),body,maximum,g,&mut actual)});assert!(turn.work<=u128::from(quoted));let step=turn.result.unwrap();assert!(step.progress.fits(g));assert_eq!(heap,(step.progress.retained_capacity_bytes,step.progress.released_bytes));born+=heap.0;released+=heap.1;}
    |
```
