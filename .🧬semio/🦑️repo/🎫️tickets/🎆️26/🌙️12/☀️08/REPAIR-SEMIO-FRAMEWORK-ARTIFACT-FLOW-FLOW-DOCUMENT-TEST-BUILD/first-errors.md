# 🩹 First Errors of `semio-framework-artifact-flow-flow-document` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:14)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:14:286
   |
14 | ...ady"{admission.take_output(&mut source,g)}else{admission.advance(g)});receipt(turn.result.unwrap().progress(),g,born,released)}
   |                   -----------             ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                   |
   |                   arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:82:9
   |
82 |  pub fn take_output(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut crate::RetainedAllocationEffect<'_>)->Retaine...
   |         ^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:14)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:14:312
   |
14 | ...urce,g)}else{admission.advance(g)});receipt(turn.result.unwrap().progress(),g,born,released)}
   |                           ------- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                           |
   |                           arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:53:9
   |
53 |  pub fn advance(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
   |         ^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:16)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:16:35
   |
16 |   for _ in 0..100000{let d=cursor.advance_demands(source.borrow(),4).unwrap();let g=grant(d);let mut denied=g;denied.maximum_items=0...
   |                                   ^^^^^^^^^^^^^^^------------------- argument #3 of type `u64` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../../🧳️owner/🦀️.rs:11:9
   |
11 |  pub fn advance_demands(&self,source:RetainedCloneRef<'_,T>,copy:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{...
   |         ^^^^^^^^^^^^^^^
help: provide the argument
   |
16 -   for _ in 0..100000{let d=cursor.advance_demands(source.borrow(),4).unwrap();let g=grant(d);let mut denied=g;denied.maximum_items=0;let(turn,born,released)=observed(||cursor.advance(source.borrow(),4,denied));assert_eq!(turn.result.unwrap().progress(),Default::default());assert_eq!((born,released),(0,0));let(turn,born,released)=observed(||cursor.advance(source.borrow(),4,g));let step=turn.result.unwrap();receipt(step.progress(),g,born,released);if matches!(step,RetainedCloneStep::Complete(_)){done=true;break}}
16 +   for _ in 0..100000{let d=cursor.advance_demands(source.borrow(), 4, /* u64 */).unwrap();let g=grant(d);let mut denied=g;denied.maximum_items=0;let(turn,born,released)=observed(||cursor.advance(source.borrow(),4,denied));assert_eq!(turn.result.unwrap().progress(),Default::default());assert_eq!((born,released),(0,0));let(turn,born,released)=observed(||cursor.advance(source.borrow(),4,g));let step=turn.result.unwrap();receipt(step.progress(),g,born,released);if matches!(step,RetainedCloneStep::Complete(_)){done=true;break}}
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:16)

```text
error[E0599]: no method named `advance` found for struct `RetainedCloneOwner<T>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:16:176
   |
16 | ...ed.maximum_items=0;let(turn,born,released)=observed(||cursor.advance(source.borrow(),4,denied));assert_eq!(turn.result.unwrap().p...
   |                                                                 ^^^^^^^
   |
help: there is a method `advance_into` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../../🧳️owner/🦀️.rs:14:2
   |
14 |  pub fn advance_into<'reply>(&mut self,source:...crate::OriginalRetirementFailure>,ValueError>{if...
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:16)

```text
error[E0599]: no method named `advance` found for struct `RetainedCloneOwner<T>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:16:350
   |
16 | ...n,released),(0,0));let(turn,born,released)=observed(||cursor.advance(source.borrow(),4,g));let step=turn.result.unwrap();receipt(...
   |                                                                 ^^^^^^^
   |
help: there is a method `advance_into` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../../🧳️owner/🦀️.rs:14:2
   |
14 |  pub fn advance_into<'reply>(&mut self,source:...crate::OriginalRetirementFailure>,ValueError>{if...
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:17)

```text
error[E0061]: this method takes 3 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:17:102
   |
17 | ...rap());let(turn,born,released)=observed(||cursor.take(g));let(output,p)=turn.result.unwrap().unwrap();receipt(p,g,born,released);
   |                                                     ^^^^--- two arguments of type `&mut RetainedAllocationEffect<'_>` and `OriginalEffectReply<'_, RetainedCloneStep, JsonBorrowError>` are missing
   |
note: expected `&mut Option<FlowHostSnapshot>`, found `RetainedCloneGrant`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:17:107
   |
17 |   assert!(done);let g=grant(cursor.take_demand().unwrap());let(turn,born,released)=observed(||cursor.take(g));let(output,p)=turn.res...
   |                                                                                                           ^
   = note: expected mutable reference `&mut std::option::Option<snapshot::FlowHostSnapshot>`
                         found struct `RetainedCloneGrant`
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../../🧳️owner/🦀️.rs:17:9
   |
17 |  pub fn take<'reply>(&mut self,output:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::Or...
   |         ^^^^
help: provide the arguments
   |
17 -   assert!(done);let g=grant(cursor.take_demand().unwrap());let(turn,born,released)=observed(||cursor.take(g));let(output,p)=turn.result.unwrap().unwrap();receipt(p,g,born,released);
17 +   assert!(done);let g=grant(cursor.take_demand().unwrap());let(turn,born,released)=observed(||cursor.take(/* &mut std::option::Option<snapshot::FlowHostSnapshot> */, /* &mut RetainedAllocationEffect<'_> */, /* OriginalEffectReply<'_, RetainedCloneStep, JsonBorrowError> */));let(output,p)=turn.result.unwrap().unwrap();receipt(p,g,born,released);
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:17)

```text
error[E0609]: no field `result` on type `Result<OriginalEffectReplyComplete<'_, RetainedCloneStep, _>, _>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:17:130
   |
17 | ...leased)=observed(||cursor.take(g));let(output,p)=turn.result.unwrap().unwrap();receipt(p,g,born,released);
   |                                                          ^^^^^^ unknown field
   |
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pa46d9/debug/build/semio-framework-artifact-flow-flow-document/af29f2c447fe4873/out/semio_framework_artifact_flow_flow_document-af29f2c447fe4873.long-type-17730425242366236328.txt'
   = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:20)

```text
error[E0599]: no method named `close_step` found for struct `RetainedCloneOwner<T>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧾️document/📦️packages/🦀️rust/../../../🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs:20:154
   |
20 | ...eased)=observed(||cursor.close_step(g));receipt(turn.result.unwrap().progress(),g,born,released)}assert!(cursor.terminal_is_empty...
   |                             ^^^^^^^^^^ method not found in `RetainedCloneOwner<snapshot::FlowHostSnapshot>`
```
