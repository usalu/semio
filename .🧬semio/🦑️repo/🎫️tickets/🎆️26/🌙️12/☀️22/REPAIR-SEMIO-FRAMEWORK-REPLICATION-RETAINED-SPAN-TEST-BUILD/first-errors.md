# 🩹 First Errors of `semio-framework-replication-retained-span` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-mesh-component-references -p semio-framework-mesh-model -p semio-framework-mesh-engine -p semio-framework-filesystem-workspace -p semio-framework-source-projection -p semio-framework-intrinsic-size -p semio-framework-geometry-primitives -p semio-framework-geometry-vector -p semio-framework-geometry-bulge -p semio-framework-geometry -p semio-framework-geometry-solids -p semio-framework-geometry-skeleton -p semio-framework-compiler -p semio-framework-replication-conflict -p semio-framework-replication-codec -p semio-framework-replication-error -p semio-framework-replication-ids -p semio-framework-replication-edit -p semio-framework-replication-mutation -p semio-framework-replication-mutation-messages -p semio-framework-replication-mutation-messages-tests -p semio-framework-mutation-diff -p semio-framework-replication-retained-diagnostic -p semio-framework-replication-retained-span`

## Error 1 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:16:230
   |
16 | ..."{admission.take_output(&mut output,funding).result.unwrap();}else{admission.advance(funding).result.unwrap();}}output.expect("st...
   |                -----------             ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                |
   |                arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:82:9
   |
82 |  pub fn take_output(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut crate::RetainedAllocationEffect<'_>)->Retaine...
   |         ^^^^^^^^^^^
```

## Error 2 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:16:279
   |
16 | ...p();}else{admission.advance(funding).result.unwrap();}}output.expect("staged byte range source")};
   |                        ------- ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                        |
   |                        arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:53:9
   |
53 |  pub fn advance(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
   |         ^^^^^^^
```

## Error 3 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:21)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:21:105
   |
21 | ...rve(||span.advance(source.borrow(),body,grant).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));}
   |               -------                      ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |               |
   |               arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🦀️.rs:19:9
   |
19 |  pub fn advance(&mut self,original:RetainedCloneRef<'_,Vec<u8>>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetire...
   |         ^^^^^^^                                                            ----------------------------------------
```

## Error 4 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:21)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:21:112
   |
21 | ...rant).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));}
   |          ^^^^^^ method not found in `RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
21 |    for grant in denied.into_iter().flatten(){let(step,heap)=observe(||span.advance(source.borrow(),body,grant).result.unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));}
   |                                                                                                                +++++++
```

## Error 5 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:22)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:22:86
   |
22 | ...rve(||span.advance(source.borrow(),body,grant).unwrap());assert!(step.progress().fits(exact));assert_eq!(heap,(step.progress().re...
   |               -------                      ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |               |
   |               arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🦀️.rs:19:9
   |
19 |  pub fn advance(&mut self,original:RetainedCloneRef<'_,Vec<u8>>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetire...
   |         ^^^^^^^                                                            ----------------------------------------
```

## Error 6 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:22)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:22:93
   |
22 | ...rant).unwrap());assert!(step.progress().fits(exact));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().rel...
   |          ^^^^^^ method not found in `RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
   |
help: one of the expressions' fields has a method of the same name
   |
22 |    let before=span.copied;let(step,heap)=observe(||span.advance(source.borrow(),body,grant).result.unwrap());assert!(step.progress().fits(exact));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(span.copied-before<=body);turns+=1;assert!(turns<10000);
   |                                                                                             +++++++
```

## Error 7 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:26)

```text
error[E0308]: mismatched types
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:26:248
   |
26 | ...){retirement.begin_granted(&mut value,grant).result.unwrap().unwrap()}else{RetainedCloneStep::Progress(retirement.step_granted(gr...
   |                 -------------            ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:42:12
   |
42 |     pub fn begin_granted<T:RetireOwned>(&mut self,value:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWor...
   |            ^^^^^^^^^^^^^
```

## Error 8 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:26)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/✂️span/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:26:324
   |
26 | ...:Progress(retirement.step_granted(grant).result.unwrap().progress())});assert!(step.progress().fits(grant));assert_eq!(heap,(step...
   |                         ^^^^^^^^^^^^-------
   |                                     ||
   |                                     |expected `usize`, found `RetainedCloneGrant`
   |                                     argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:47:12
   |
47 |     pub fn step_granted(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let gra...
   |            ^^^^^^^^^^^^
help: provide the argument
   |
26 -   while value.is_some()||!retirement.is_empty(){let demand=retirement.next_owner_demands::<Vec<u8>>(value.is_some(),&None,body).unwrap();let grant=quote(demand);let(step,heap)=observe(||if retirement.is_empty(){retirement.begin_granted(&mut value,grant).result.unwrap().unwrap()}else{RetainedCloneStep::Progress(retirement.step_granted(grant).result.unwrap().progress())});assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}
26 +   while value.is_some()||!retirement.is_empty(){let demand=retirement.next_owner_demands::<Vec<u8>>(value.is_some(),&None,body).unwrap();let grant=quote(demand);let(step,heap)=observe(||if retirement.is_empty(){retirement.begin_granted(&mut value,grant).result.unwrap().unwrap()}else{RetainedCloneStep::Progress(retirement.step_granted(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap().progress())});assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}
   |
```
