# 🩹 First Errors of `semio-framework-artifact-flow-flow-copy` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:231)

```text
error[E0432]: unresolved import `semio_framework_value::FactoryRetirementAdmissionError`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:231:7
    |
231 |   use semio_framework_value::FactoryRetirementAdmissionError;
    |       ^^^^^^^^^^^^^^^^^^^^^^^-------------------------------
    |                              |
    |                              no `FactoryRetirementAdmissionError` in the root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:17)

```text
error[E0407]: method `retirement` is not a member of trait `semio_framework_value::retirement::RetireOwned`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:17:5
   |
17 |     fn retirement(mut self)->Box<dyn semio_framework_value::retirement::RetirementCursor> {self.host_snapshot.take().unwrap().retirement()}
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a member of trait `semio_framework_value::retirement::RetireOwned`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:230)

```text
error[E0407]: method `preborn_factory_retirement` is not a member of trait `semio_framework_value::FactoryRetirement`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:230:2
    |
230 |    fn preborn_factory_retirement(self:Arc<Self>,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<(Box<dyn semi...
    |    ^  -------------------------- help: there is an associated function with a similar name: `prepare_factory_retirement`
    |  __|
    | |
231 | |   use semio_framework_value::FactoryRetirementAdmissionError;
232 | |   if grant.maximum_items==0||grant.maximum_capacity_bytes<size_of::<RefusedTicket>()||grant.maximum_depth==0{return semio_framewo...
233 | |   let refused=!self.0.swap(true,Ordering::SeqCst);let original=refused.then(||self.clone() as Arc<dyn semio_framework_value::Fact...
234 | |   let result=if refused{Err(FactoryRetirementAdmissionError{error:ValueError::literal(ValueRefusalKind::AllocationFailed,"origina...
235 | |  }
    | |__^ not a member of trait `semio_framework_value::FactoryRetirement`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:23)

```text
error[E0425]: cannot find function `admit_shared_retirement` in module `semio_framework_value::retirement::arc_custody`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:23:201
    |
 23 | ...)> {semio_framework_value::retirement::arc_custody::admit_shared_retirement(root,grant,false)}
    |                                                        ^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🔗️arc-custody/🦀️.rs:120:1
    |
120 | pub fn admit_shared_retirement_into<'reply,T...rate::OriginalRetirementFailure>,ValueError>{
    | --------------------------------------------...-------------------------------------------- similarly named function `admit_shared_retirement_into` defined here
    |
help: a function with a similar name exists
    |
 23 |     fn retire(&self,root:Arc<Root>,grant:RetainedCloneGrant)->Result<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress),(ValueError,Arc<Root>)> {semio_framework_value::retirement::arc_custody::admit_shared_retirement_into(root,grant,false)}
    |                                                                                                                                                                                                                                +++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:230)

```text
error[E0425]: cannot find type `FactoryRetirementAdmissionError` in crate `semio_framework_value`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:230:220
    |
230 | ...gress),semio_framework_value::FactoryRetirementAdmissionError>{
    |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_value`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:239)

```text
error[E0425]: cannot find function `admit_shared_retirement` in module `semio_framework_value::retirement::arc_custody`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:239:233
    |
239 | ...>)>{semio_framework_value::retirement::arc_custody::admit_shared_retirement(root,grant,false)}
    |                                                        ^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🔗️arc-custody/🦀️.rs:120:1
    |
120 | pub fn admit_shared_retirement_into<'reply,T...rate::OriginalRetirementFailure>,ValueError>{
    | --------------------------------------------...-------------------------------------------- similarly named function `admit_shared_retirement_into` defined here
    |
help: a function with a similar name exists
    |
239 |  fn retire(&self,root:Arc<Root>,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress),(ValueError,Arc<Root>)>{semio_framework_value::retirement::arc_custody::admit_shared_retirement_into(root,grant,false)}
    |                                                                                                                                                                                                                                                                +++++
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:16)

```text
error[E0046]: not all trait items implemented, missing: `RetirementCursor`, `retirement_seed`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:16:1
   |
16 | impl semio_framework_value::retirement::RetireOwned for Root {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `RetirementCursor`, `retirement_seed` in implementation
   |
   = help: implement the missing item: `type RetirementCursor = /* Type */;`
   = help: implement the missing item: `fn retirement_seed(self) -> <Self as semio_framework_value::RetireOwned>::RetirementCursor { todo!() }`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:22)

```text
error[E0053]: method `retirement_birth_bytes` has an incompatible type for trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/📦️packages/🦀️rust/../../🧪️tests/📑️copy/🦀️.rs:22:39
   |
22 | ...th_bytes(&self,_:&Arc<Root>)->usize {semio_framework_value::retirement::arc_custody::shared_retirement_birth_bytes::<Root>()}
   |                     ^^^^^^^^^^ expected `SharedOriginalStorage<tests::Root>`, found `SharedAllocation<tests::Root>`
   |
   = note: expected signature `fn(&RootFactory, &SharedOriginalStorage<tests::Root>) -> _`
              found signature `fn(&RootFactory, &SharedAllocation<tests::Root>) -> _`
help: change the parameter type to match the trait
   |
22 -     fn retirement_birth_bytes(&self,_:&Arc<Root>)->usize {semio_framework_value::retirement::arc_custody::shared_retirement_birth_bytes::<Root>()}
22 +     fn retirement_birth_bytes(&self,_:&SharedOriginalStorage<tests::Root>)->usize {semio_framework_value::retirement::arc_custody::shared_retirement_birth_bytes::<Root>()}
   |
```
