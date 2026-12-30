# 🩹 First Errors of `semio-framework-value-dictionary` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:41Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-native-array-backing -p semio-framework-value-native-clone-engine -p semio-framework-value-dynamic-clone-tests -p semio-framework-value-paged-clone -p semio-framework-value-native-clone-backing -p semio-framework-value-native-cursor-backing -p semio-framework-value-original-slot -p semio-framework-value-clone-source -p semio-framework-value-clone-source-testing -p semio-framework-value-clone-source-lease -p semio-framework-value-retained-map-edit -p semio-framework-value-retained-map -p semio-framework-value-native-bounded-ordering -p semio-framework-value-retained-clone-integration -p semio-framework-value-retained-clone -p semio-framework-value-retained-clone-tests -p semio-framework-value-clone-selection -p semio-framework-value-schema -p semio-framework-value-derive-root -p semio-framework-value-native-sorted -p semio-framework-value-dictionary -p semio-framework-value-receiving -p semio-framework-pack-async -p semio-framework-pack-error`

## Error 1 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14:290
   |
14 | ...);cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();assert!(cursor.ve...
   |             -------                       ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |             |
   |             arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🦀️.rs:37:9
   |
37 |  pub fn advance(&mut self,left:RetainedCloneRef<'_,S>,right:RetainedCloneRef<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->Result...
   |         ^^^^^^^                                                                    ----------------------------------------
```

## Error 2 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14:345
   |
14 | ...);cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();assert!(cursor.verify(a.borrow(),swap.borrow()).is_err());assert!(cursor...
   |             -------                       ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |             |
   |             arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🦀️.rs:37:9
   |
37 |  pub fn advance(&mut self,left:RetainedCloneRef<'_,S>,right:RetainedCloneRef<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->Result...
   |         ^^^^^^^                                                                    ----------------------------------------
```

## Error 3 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14:552
   |
14 | ..._is_empty(){cursor.close_step(grant()).unwrap();}for source in [&mut a,&mut b,&mut swap]{while !source.terminal_is_empty(){source...
   |                       ---------- ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                       |
   |                       arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🦀️.rs:52:9
   |
52 |  pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let g=effect.grant();le...
   |         ^^^^^^^^^^           ----------------------------------------
```

## Error 4 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14:652
    |
 14 | ...al_is_empty(){source.close_step(grant()).result.unwrap();}}}
    |                         ^^^^^^^^^^---------
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:105:9
    |
105 |  pub fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let grant=e...
    |         ^^^^^^^^^^
help: provide the argument
    |
 14 - fn source_issuer_substitution_is_rejected_while_original_aliases_remain_held(){let(mut a,_)=(admit(DslValue::Null),());let(mut b,_)=(admit(DslValue::Null),());let(mut swap,_)=(admit(DslValue::Null),());let mut cursor=QuestionValueEqualityCursor::new();cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();assert!(cursor.verify(a.borrow(),swap.borrow()).is_err());assert!(cursor.verify(swap.borrow(),b.borrow()).is_err());cursor.begin_close();while !cursor.terminal_is_empty(){cursor.close_step(grant()).unwrap();}for source in [&mut a,&mut b,&mut swap]{while !source.terminal_is_empty(){source.close_step(grant()).result.unwrap();}}}
 14 + fn source_issuer_substitution_is_rejected_while_original_aliases_remain_held(){let(mut a,_)=(admit(DslValue::Null),());let(mut b,_)=(admit(DslValue::Null),());let(mut swap,_)=(admit(DslValue::Null),());let mut cursor=QuestionValueEqualityCursor::new();cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();cursor.advance(a.borrow(),b.borrow(),grant()).unwrap();assert!(cursor.verify(a.borrow(),swap.borrow()).is_err());assert!(cursor.verify(swap.borrow(),b.borrow()).is_err());cursor.begin_close();while !cursor.terminal_is_empty(){cursor.close_step(grant()).unwrap();}for source in [&mut a,&mut b,&mut swap]{while !source.terminal_is_empty(){source.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap();}}}
    |
```

## Error 5 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:14:672
   |
14 | ...source.terminal_is_empty(){source.close_step(grant()).result.unwrap();}}}
   |                                                          ^^^^^^ unknown field
```

## Error 6 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:17)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:17:451
   |
17 | ...ursor.advance(left.borrow(),right.borrow(),grant()).unwrap();capacity+=step.progress.retained_capacity_bytes;}assert_eq!(cursor.r...
   |          -------                              ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |          |
   |          arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🦀️.rs:37:9
   |
37 |  pub fn advance(&mut self,left:RetainedCloneRef<'_,S>,right:RetainedCloneRef<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->Result...
   |         ^^^^^^^                                                                    ----------------------------------------
```

## Error 7 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:17)

```text
error[E0277]: the trait bound `&mut RetainedAllocationEffect<'_>: Default` is not satisfied
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:17:832
   |
17 | ...sor.rebind_step(Default::default()).unwrap().progress(),Default::default());let step=cursor.rebind_step(grant()).unwrap();born+=s...
   |                    ^^^^^^^^^^^^^^^^^^ the trait `Default` is not implemented for `&mut RetainedAllocationEffect<'_>`
   |
help: consider mutably borrowing here
   |
17 | fn settled_original_value_pairs_rebind_into_the_same_funded_paged_workspace(){let mut cursor=QuestionValueEqualityCursor::new();assert!(cursor.ready_to_bind());assert!(cursor.begin_rebind().is_err());let mut capacity=0;let mut first_capacity=0;for row in 0..256{let(mut left,_)=(admit(DslValue::uint(row)),());let(mut right,_)=(admit(DslValue::uint(row+row%2)),());while cursor.result().is_none(){let step=cursor.advance(left.borrow(),right.borrow(),grant()).unwrap();capacity+=step.progress.retained_capacity_bytes;}assert_eq!(cursor.result(),Some(row%2==0));if row==0{first_capacity=capacity}else{assert_eq!(capacity,first_capacity)}cursor.begin_rebind().unwrap();assert!(cursor.demand(left.borrow(),right.borrow(),grant().maximum_copy_bytes).is_err());let mut born=0usize;let mut freed=0usize;loop{assert_eq!(cursor.rebind_step(&mut Default::default()).unwrap().progress(),Default::default());let step=cursor.rebind_step(grant()).unwrap();born+=step.progress().retained_capacity_bytes;freed+=step.progress().released_bytes;if matches!(step,RetainedCloneStep::Complete(_)){break}}assert_eq!(born,freed);assert!(cursor.ready_to_bind());assert!(cursor.verify_original(right.borrow()).is_err());while !right.terminal_is_empty(){right.close_step(grant()).result.unwrap();}while !left.terminal_is_empty(){left.close_step(grant()).result.unwrap();}}cursor.begin_close();let mut released=0;while !cursor.terminal_is_empty(){released+=cursor.close_step(grant()).unwrap().progress().released_bytes;}assert_eq!(released,capacity);}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                ++++
```

## Error 8 (🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:17)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🧪️tests.rs:17:920
   |
17 | ...);let step=cursor.rebind_step(grant()).unwrap();born+=step.progress().retained_capacity_bytes;freed+=step.progress().released_byt...
   |                      ----------- ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                      |
   |                      arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧾️dictionary/📦️packages/🦀️rust/../../🟰️equal/🦀️.rs:49:9
   |
49 |  pub fn rebind_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let g=effect.grant();l...
   |         ^^^^^^^^^^^           ----------------------------------------
```
