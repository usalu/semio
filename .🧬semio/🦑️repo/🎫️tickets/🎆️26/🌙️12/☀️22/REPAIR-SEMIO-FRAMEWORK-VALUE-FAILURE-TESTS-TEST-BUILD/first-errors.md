# 🩹 First Errors of `semio-framework-value-failure-tests` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:58)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:58:289
   |
58 | ...e;let mut effect=RetainedAllocationEffect::new(grant,row["maximumWork"].as_u64().unwrap(),&mut actual);
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------------------------- argument #4 of type `&mut dyn OriginalWorkSink` is missing
   |
note: associated function defined here
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../📦️effect/🦀️.rs:13:9
   |
13 |  pub fn new(grant:RetainedCloneGrant,maximum_work_units:u64,actual:&'a mut Option<usize>,work:&'a mut dyn OriginalWorkSink)->Self{le...
   |         ^^^
help: provide the argument
   |
58 -   let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:if row["copy"]=="short"{demand.copy_bytes.saturating_sub(1)}else{demand.copy_bytes},maximum_capacity_bytes:capacity,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant,row["maximumWork"].as_u64().unwrap(),&mut actual);
58 +   let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:if row["copy"]=="short"{demand.copy_bytes.saturating_sub(1)}else{demand.copy_bytes},maximum_capacity_bytes:capacity,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant, row["maximumWork"].as_u64().unwrap(), &mut actual, /* &mut dyn OriginalWorkSink */);
   |
```

## Error 2 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:60)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:60:110
   |
60 | ...as usize);assert_eq!(turn.work,row["reportedWork"].as_u64().unwrap());assert_eq!(actual.is_some(),row["marker"].as_bool().unwrap(...
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u128`, found `u64`
   |
help: you can convert a `u64` to a `u128`
   |
60 |   assert_eq!(heap,(0,0));assert_eq!(attempts,row["attempts"].as_u64().unwrap()as usize);assert_eq!(turn.work,row["reportedWork"].as_u64().unwrap().into());assert_eq!(actual.is_some(),row["marker"].as_bool().unwrap());if actual.is_some(){assert_eq!(actual,Some(0))}
   |                                                                                                                                                   +++++++
```

## Error 3 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:69)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:69:148
   |
69 | ...e;let mut effect=RetainedAllocationEffect::new(grant,law["deniedWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||se...
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------- argument #4 of type `&mut dyn OriginalWorkSink` is missing
   |
note: associated function defined here
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../📦️effect/🦀️.rs:13:9
   |
13 |  pub fn new(grant:RetainedCloneGrant,maximum_work_units:u64,actual:&'a mut Option<usize>,work:&'a mut dyn OriginalWorkSink)->Self{le...
   |         ^^^
help: provide the argument
   |
69 -  let grant=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:bytes,maximum_depth:1,..Default::default()};let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant,law["deniedWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effect));assert!(matches!(step,semio_framework_value_retirement::retirement::RetirementStep::BudgetExhausted));assert_eq!(heap,(0,0));assert_eq!(actual,None);assert!(!semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
69 +  let grant=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:bytes,maximum_depth:1,..Default::default()};let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant, law["deniedWork"].as_u64().unwrap(), &mut actual, /* &mut dyn OriginalWorkSink */);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effect));assert!(matches!(step,semio_framework_value_retirement::retirement::RetirementStep::BudgetExhausted));assert_eq!(heap,(0,0));assert_eq!(actual,None);assert!(!semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
   |
```

## Error 4 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:69)

```text
error[E0782]: expected a type, found a trait
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:69:258
   |
69 | ...actual);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effe...
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
69 |  let grant=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:bytes,maximum_depth:1,..Default::default()};let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant,law["deniedWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||<dyn semio_framework_value_retirement::retirement::RetirementCursor>::close_step(&mut cursor,&mut effect));assert!(matches!(step,semio_framework_value_retirement::retirement::RetirementStep::BudgetExhausted));assert_eq!(heap,(0,0));assert_eq!(actual,None);assert!(!semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
   |                                                                                                                                                                                                                                                                  ++++                                                               +
```

## Error 5 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:70)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:70:37
   |
70 | ...e;let mut effect=RetainedAllocationEffect::new(grant,law["releaseWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||s...
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------------------------------------------- argument #4 of type `&mut dyn OriginalWorkSink` is missing
   |
note: associated function defined here
  --> 🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../📦️effect/🦀️.rs:13:9
   |
13 |  pub fn new(grant:RetainedCloneGrant,maximum_work_units:u64,actual:&'a mut Option<usize>,work:&'a mut dyn OriginalWorkSink)->Self{le...
   |         ^^^
help: provide the argument
   |
70 -  let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant,law["releaseWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effect));match step{semio_framework_value_retirement::retirement::RetirementStep::Progress(progress,work)=>{assert_eq!(work,law["releaseWork"].as_u64().unwrap());assert_eq!(progress.released_bytes,bytes)},_=>panic!("funded spare-node release did not complete its actual action")}assert_eq!(heap,(0,bytes));assert_eq!(actual,None);assert!(semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
70 +  let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant, law["releaseWork"].as_u64().unwrap(), &mut actual, /* &mut dyn OriginalWorkSink */);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effect));match step{semio_framework_value_retirement::retirement::RetirementStep::Progress(progress,work)=>{assert_eq!(work,law["releaseWork"].as_u64().unwrap());assert_eq!(progress.released_bytes,bytes)},_=>panic!("funded spare-node release did not complete its actual action")}assert_eq!(heap,(0,bytes));assert_eq!(actual,None);assert!(semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
   |
```

## Error 6 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:70)

```text
error[E0782]: expected a type, found a trait
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:70:148
   |
70 | ...actual);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effe...
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
70 |  let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant,law["releaseWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||<dyn semio_framework_value_retirement::retirement::RetirementCursor>::close_step(&mut cursor,&mut effect));match step{semio_framework_value_retirement::retirement::RetirementStep::Progress(progress,work)=>{assert_eq!(work,law["releaseWork"].as_u64().unwrap());assert_eq!(progress.released_bytes,bytes)},_=>panic!("funded spare-node release did not complete its actual action")}assert_eq!(heap,(0,bytes));assert_eq!(actual,None);assert!(semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
   |                                                                                                                                                    ++++                                                               +
```

## Error 7 (🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:70)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/🧪️tests/📦️packages/🦀️rust/../../parts.rs:70:364
   |
70 | ...rogress,work)=>{assert_eq!(work,law["releaseWork"].as_u64().unwrap());assert_eq!(progress.released_bytes,bytes)},_=>panic!("funde...
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u128`, found `u64`
   |
help: you can convert a `u64` to a `u128`
   |
70 |  let mut actual=None;let mut effect=RetainedAllocationEffect::new(grant,law["releaseWork"].as_u64().unwrap(),&mut actual);let(step,heap)=observe(||semio_framework_value_retirement::retirement::RetirementCursor::close_step(&mut cursor,&mut effect));match step{semio_framework_value_retirement::retirement::RetirementStep::Progress(progress,work)=>{assert_eq!(work,law["releaseWork"].as_u64().unwrap().into());assert_eq!(progress.released_bytes,bytes)},_=>panic!("funded spare-node release did not complete its actual action")}assert_eq!(heap,(0,bytes));assert_eq!(actual,None);assert!(semio_framework_value_retirement::retirement::RetirementCursor::terminal_is_empty(&cursor));
   |                                                                                                                                                                                                                                                                                                                                                                                                                +++++++
```
