# 🩹 First Errors of `semio-os-store-read` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T19:16:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:822
    |
 10 | ...nwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(de...
    |                             ^^^^^^^^^^-----------------------------------------------------
    |                                       ||
    |                                       |expected `usize`, found `RetainedCloneGrant`
    |                                       argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:156:8
    |
156 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 10 -  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
 10 +  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0615]: attempted to take value of method `work` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:904
   |
10 | ...maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let ...
   |                                                        ^^^^ method, not a field
   |
help: use parentheses to call the method
   |
10 |  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work(),0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            ++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:930
   |
10 | ...demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(g...
   |                                                          ^^^^^^ unknown field
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:993
    |
 10 | ...);let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)...
    |                      ^^^^^^^^^^---------------
    |                                ||
    |                                |expected `usize`, found `RetainedCloneGrant`
    |                                argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:156:8
    |
156 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 10 -  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
 10 +  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0615]: attempted to take value of method `work` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:1036
   |
10 | ...st=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ i...
   |                                                        ^^^^ method, not a field
   |
help: use parentheses to call the method
   |
10 |  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work(),1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                ++
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:1058
   |
10 | ...grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner...
   |                                                          ^^^^^^ unknown field
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:1219
    |
 10 | ...();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal...
    |                      ^^^^^^^^^^---------------
    |                                ||
    |                                |expected `usize`, found `RetainedCloneGrant`
    |                                argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:156:8
    |
156 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 10 -  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
 10 +  let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(vec!["original".to_owned()]).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:semio_os_vcs::ArtifactHistoryDirectoryCursor::<Vec<String>>::copy_bytes(),maximum_depth:1,..Default::default()};let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut cursor=None;assert!(semio_os_vcs::ArtifactHistoryDirectoryCursor::admit_tail(&mut ledger,1,g,&mut cursor).result.unwrap().0);panic!("cancel original directory turn")}));assert!(caught.is_err());let mut owner=ArtifactStoreHistoryLedgerRetirement::new(ledger,Arc::clone(&factory));let demand=owner.next_demand(4096).unwrap();let denied=owner.close_step(RetainedCloneGrant{maximum_items:0,..grant(demand)});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());let first=owner.close_step(grant(demand));assert_eq!(first.work,1);assert!(first.result.unwrap().progress().fits(grant(demand)));for _ in 0..100000{if owner.terminal_is_empty(){break}let demand=owner.next_demand(4096).unwrap();let turn=owner.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_empty());close_factory(factory);
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:10:1258
   |
10 | ...let turn=owner.close_step(grant(demand));assert!(turn.result.unwrap().progress().fits(grant(demand)));}assert!(owner.terminal_is_...
   |                                                          ^^^^^^ unknown field
```
