# 🩹 First Errors of `semio-os-flow-host-source` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:00:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:7)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:7:1200
   |
 7 | ...orn,free)=observe(||cursor.step(&sources.tree,RetainedCloneGrant{maximum_items:0,..grant}).unwrap());assert!(result.is_none());as...
   |                               ----               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                               |
   |                               arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🦀️.rs:20:9
   |
20 |  pub fn step(&mut self,tree:&Tree,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<HistoryFoldIndex<String,Dictionary>>,Valu...
   |         ^^^^                      ----------------------------------------
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:7)

```text
error[E0599]: no method named `last_turn_work` found for struct `seeds::FlowEvaluationSeeds` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:7:1353
   |
 7 | ...lt::default());assert_eq!(cursor.last_turn_work(),0);assert_eq!((born,free),(0,0));}let(result,born,free)=observe(||cursor.step(&...
   |                                     ^^^^^^^^^^^^^^ method not found in `seeds::FlowEvaluationSeeds`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🦀️.rs:11:1
   |
11 | pub struct FlowEvaluationSeeds{owners:ManuallyDrop<Option<SeedOwners>>,retirement:Option<ControlledRetirement<SeedOwners>>,source:us...
   | ------------------------------ method `last_turn_work` not found for this struct
   |
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following traits define an item `last_turn_work`, perhaps you need to implement one of them:
           candidate #1: `ArtifactReplayPreparation`
           candidate #2: `ArtifactStoreOneItemPreparation`
           candidate #3: `ErasedControlledRetirement`
           candidate #4: `PagedOneItemEdit`
           candidate #5: `SemanticEdit`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:7)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:7:1462
   |
 7 | ...bserve(||cursor.step(&sources.tree,grant).unwrap());assert!(cursor.step_progress().fits(grant));assert_eq!((born,free),(cursor.st...
   |                    ----               ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                    |
   |                    arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🦀️.rs:20:9
   |
20 |  pub fn step(&mut self,tree:&Tree,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<HistoryFoldIndex<String,Dictionary>>,Valu...
   |         ^^^^                      ----------------------------------------
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8:353
   |
 8 | ...observe(||cursor.close_step(grant).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child...
   |                     ^^^^^^^^^^-------
   |                               ||
   |                               |expected `usize`, found `RetainedCloneGrant`
   |                               argument #2 of type `&mut protocol::RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🦀️.rs:40:9
   |
40 |  pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
   |         ^^^^^^^^^^           ---------- ----------------------------------------
help: provide the argument
   |
 8 -  cursor.begin_close();for _ in 0..1000000{if cursor.terminal_is_empty(){break}let demand=cursor.next_close_demands(copy).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,born,free)=observe(||cursor.close_step(grant).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child work");assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(cursor.terminal_is_empty());let(_,born,free)=observe(||drop(cursor));assert_eq!((born,free),(0,0));let(mut owner,born,free)=observe(||ControlledRetirement::new(sources).unwrap_or_else(|_|unreachable!()));assert_eq!((born,free),(0,0));for _ in 0..1000000{if owner.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(step,born,free)=observe(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(owner.terminal_is_empty());assert_eq!(original+births,releases);let(_,born,free)=observe(||drop(owner));assert_eq!((born,free),(0,0));}}}}
 8 +  cursor.begin_close();for _ in 0..1000000{if cursor.terminal_is_empty(){break}let demand=cursor.next_close_demands(copy).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,born,free)=observe(||cursor.close_step(/* usize */, /* &mut protocol::RetainedAllocationEffect<'_> */).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child work");assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(cursor.terminal_is_empty());let(_,born,free)=observe(||drop(cursor));assert_eq!((born,free),(0,0));let(mut owner,born,free)=observe(||ControlledRetirement::new(sources).unwrap_or_else(|_|unreachable!()));assert_eq!((born,free),(0,0));for _ in 0..1000000{if owner.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(step,born,free)=observe(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(owner.terminal_is_empty());assert_eq!(original+births,releases);let(_,born,free)=observe(||drop(owner));assert_eq!((born,free),(0,0));}}}}
   |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8)

```text
error[E0599]: no method named `unwrap` found for enum `protocol::RetainedWorkPoll<T, E>` in the current scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8:371
  |
8 | ...grant).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child work");assert!(step.progress...
  |           ^^^^^^ method not found in `protocol::RetainedWorkPoll<neural_engine::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8)

```text
error[E0599]: no method named `last_turn_work` found for struct `seeds::FlowEvaluationSeeds` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8:396
   |
 8 | ...(grant).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child work");assert!(step.progre...
   |                                     ^^^^^^^^^^^^^^ method not found in `seeds::FlowEvaluationSeeds`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🦀️.rs:11:1
   |
11 | pub struct FlowEvaluationSeeds{owners:ManuallyDrop<Option<SeedOwners>>,retirement:Option<ControlledRetirement<SeedOwners>>,source:us...
   | ------------------------------ method `last_turn_work` not found for this struct
   |
   = help: items from traits can only be used if the trait is implemented and in scope
   = note: the following traits define an item `last_turn_work`, perhaps you need to implement one of them:
           candidate #1: `ArtifactReplayPreparation`
           candidate #2: `ArtifactStoreOneItemPreparation`
           candidate #3: `ErasedControlledRetirement`
           candidate #4: `PagedOneItemEdit`
           candidate #5: `SemanticEdit`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8:1222
    |
  8 | ...ee)=observe(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_...
    |                        ^^^^-------
    |                            ||
    |                            |expected `usize`, found `RetainedCloneGrant`
    |                            argument #2 of type `&mut protocol::RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
  8 -  cursor.begin_close();for _ in 0..1000000{if cursor.terminal_is_empty(){break}let demand=cursor.next_close_demands(copy).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,born,free)=observe(||cursor.close_step(grant).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child work");assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(cursor.terminal_is_empty());let(_,born,free)=observe(||drop(cursor));assert_eq!((born,free),(0,0));let(mut owner,born,free)=observe(||ControlledRetirement::new(sources).unwrap_or_else(|_|unreachable!()));assert_eq!((born,free),(0,0));for _ in 0..1000000{if owner.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(step,born,free)=observe(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(owner.terminal_is_empty());assert_eq!(original+births,releases);let(_,born,free)=observe(||drop(owner));assert_eq!((born,free),(0,0));}}}}
  8 +  cursor.begin_close();for _ in 0..1000000{if cursor.terminal_is_empty(){break}let demand=cursor.next_close_demands(copy).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,born,free)=observe(||cursor.close_step(grant).unwrap());assert!(cursor.last_turn_work()<=1,"one raw close event must expose its actual child work");assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(cursor.terminal_is_empty());let(_,born,free)=observe(||drop(cursor));assert_eq!((born,free),(0,0));let(mut owner,born,free)=observe(||ControlledRetirement::new(sources).unwrap_or_else(|_|unreachable!()));assert_eq!((born,free),(0,0));for _ in 0..1000000{if owner.terminal_is_empty(){break}let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(step,born,free)=observe(||owner.step(/* usize */, /* &mut protocol::RetainedAllocationEffect<'_> */).unwrap());assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=born;releases+=free;}assert!(owner.terminal_is_empty());assert_eq!(original+births,releases);let(_,born,free)=observe(||drop(owner));assert_eq!((born,free),(0,0));}}}}
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8)

```text
error[E0599]: no method named `unwrap` found for enum `protocol::RetainedWorkPoll<T, E>` in the current scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/📦️packages/🦀️rust/../../🌱️seeds/🧪️tests/🦀️.rs:8:1234
  |
8 | ...grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((born,free),(step.progress().retained_capacity_bytes,step.progres...
  |           ^^^^^^ method not found in `protocol::RetainedWorkPoll<neural_engine::RetainedCloneStep, OriginalRetirementFailure>`
```
