# 🩹 First Errors of `semio-os-infinite-board-schema` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T0000`, checked on g1-server at 2026-12-14T10:33:41Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-infinite-board-normal-host -p semio-os-infinite-board-normal-fill -p semio-os-infinite-board-dag-graph -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:18)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:18:88
    |
 18 | ...00{if matches!(owner.close_step(grant()).unwrap(),RetainedCloneStep::Complete(_))&&owner.terminal_is_empty(){return}}panic!("ret...
    |                         ^^^^^^^^^^---------
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:156:8
    |
156 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 18 - fn drain(owner:&mut dyn ErasedSnapshotRetirement){for _ in 0..100000{if matches!(owner.close_step(grant()).unwrap(),RetainedCloneStep::Complete(_))&&owner.terminal_is_empty(){return}}panic!("retained test owner did not close")}
 18 + fn drain(owner:&mut dyn ErasedSnapshotRetirement){for _ in 0..100000{if matches!(owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap(),RetainedCloneStep::Complete(_))&&owner.terminal_is_empty(){return}}panic!("retained test owner did not close")}
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:18)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:18:108
   |
18 | ...lose_step(grant()).unwrap(),RetainedCloneStep::Complete(_))&&owner.terminal_is_empty(){return}}panic!("retained test owner did no...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:20)

```text
error[E0308]: arguments to this function are incorrect
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:20:52
    |
 20 | fn retire<T:RetireOwned>(value:T){let(mut owner,_)=admit_owned_retirement(value,grant()).map_err(|(error,_)|error).unwrap();drain(o...
    |           - found this type parameter              ^^^^^^^^^^^^^^^^^^^^^^       ------- expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |
note: expected `&mut Option<_>`, found type parameter `T`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:20:75
    |
 20 | fn retire<T:RetireOwned>(value:T){let(mut owner,_)=admit_owned_retirement(value,grant()).map_err(|(error,_)|error).unwrap();drain(o...
    |                                                                           ^^^^^
    = note: expected mutable reference `&mut std::option::Option<_>`
                  found type parameter `T`
note: function defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:746:8
    |
746 | pub fn admit_owned_retirement<T:RetireOwned>(value:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::Retained...
    |        ^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:20)

```text
error[E0599]: no method named `map_err` found for struct `RetainedWorkOutcome<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:20:90
   |
20 | ...(value,grant()).map_err(|(error,_)|error).unwrap();drain(owner.as_mut())}
   |                    ^^^^^^^ method not found in `RetainedWorkOutcome<Option<(Box<dyn ErasedSnapshotRetirement>, _)>>`
   |
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p36438/debug/build/semio-os-infinite-board-schema/fd9d79c79f79e740/out/board_schema_progress-fd9d79c79f79e740.long-type-17890591019989826810.txt'
   = note: consider using `--verbose` to print the full type name to the console
help: one of the expressions' fields has a method of the same name
   |
20 | fn retire<T:RetireOwned>(value:T){let(mut owner,_)=admit_owned_retirement(value,grant()).result.map_err(|(error,_)|error).unwrap();drain(owner.as_mut())}
   |                                                                                          +++++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34:302
   |
34 | ...(!cursor.step(source,0,&mut control,io_grant()).unwrap());assert_eq!((cursor.position(),control.owned_bytes()),before);let demand...
   |             ----                       ^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |             |
   |             arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🔌️dag-input-cursor-and-field-helpers/🦀️.rs:32:12
   |
32 |     pub fn step(&mut self,source:&str,maximum_units:usize,control:&mut NativeDecodeControl<'_>,effect:&mut semio_framework_value::Re...
   |            ^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34:403
   |
34 | ...s()),before);let demand=cursor.normal_step_demands(source).unwrap();for axis in 0..5{let mut denied=io_grant();let relevant=match...
   |                                   ^^^^^^^^^^^^^^^^^^^-------- argument #2 of type `usize` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🔌️dag-input-cursor-and-field-helpers/🦀️.rs:22:12
   |
22 |     pub fn normal_step_demands(&self,source:&str,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
   |            ^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
34 |     loop{let mut observe=|_|live.get();let mut control=match receipt.take(){Some(receipt)=>NativeDecodeControl::resume(receipt,&mut observe).unwrap(),None=>NativeDecodeControl::new_retained(&mut observe)};let before=(cursor.position(),control.owned_bytes());assert!(!cursor.step(source,0,&mut control,io_grant()).unwrap());assert_eq!((cursor.position(),control.owned_bytes()),before);let demand=cursor.normal_step_demands(source, /* usize */).unwrap();for axis in 0..5{let mut denied=io_grant();let relevant=match axis{0=>{denied.maximum_items=0;true},1=>{denied.maximum_copy_bytes=0;demand.copy_bytes!=0},2=>{denied.maximum_capacity_bytes=0;demand.capacity_bytes!=0},3=>{denied.maximum_release_bytes=0;demand.release_bytes!=0},_=>{denied.maximum_depth=0;demand.depth!=0}};if relevant{assert!(!cursor.step(source,1,&mut control,denied).unwrap());assert_eq!(cursor.normal_step_progress(),Default::default());assert_eq!((cursor.position(),control.owned_bytes()),before);}}let complete=cursor.step(source,1,&mut control,io_grant()).unwrap();assert!(control.owned_bytes()>=previous_owned);previous_owned=control.owned_bytes();receipt=Some(control.pause().unwrap());turns+=1;assert!(turns<100000);if complete{break}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                             +++++++++++++
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34:816
   |
34 | ...t!(!cursor.step(source,1,&mut control,denied).unwrap());assert_eq!(cursor.normal_step_progress(),Default::default());assert_eq!((...
   |               ----                       ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |               |
   |               arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🔌️dag-input-cursor-and-field-helpers/🦀️.rs:32:12
   |
32 |     pub fn step(&mut self,source:&str,maximum_units:usize,control:&mut NativeDecodeControl<'_>,effect:&mut semio_framework_value::Re...
   |            ^^^^
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🧪️tests/📊️progress/🦀️.rs:34:1005
   |
34 | ...e=cursor.step(source,1,&mut control,io_grant()).unwrap();assert!(control.owned_bytes()>=previous_owned);previous_owned=control.ow...
   |             ----                       ^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |             |
   |             arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🧬️schema/📦️packages/🦀️rust/../../🔌️dag-input-cursor-and-field-helpers/🦀️.rs:32:12
   |
32 |     pub fn step(&mut self,source:&str,maximum_units:usize,control:&mut NativeDecodeControl<'_>,effect:&mut semio_framework_value::Re...
   |            ^^^^
```
