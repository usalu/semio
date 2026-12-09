# 🩹 First Errors of `semio-os-store-tests-03` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:210)

```text
error[E0407]: method `last_turn_work` is not a member of trait `RetainedCloneEditCursor`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:210:5
    |
210 |     fn last_turn_work(&self)->u64{self.last_work}
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a member of trait `RetainedCloneEditCursor`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:466)

```text
error[E0407]: method `last_turn_work` is not a member of trait `RetainedCloneEditCursor`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:466:5
    |
466 |     fn last_turn_work(&self)->u64{0}
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a member of trait `RetainedCloneEditCursor`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:114)

```text
error[E0050]: method `close_step` has 2 parameters but the declaration in trait `semio_os_store_testing_prelude::ArtifactEphemeralOneItemPreparation::close_step` has 3
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:114:19
    |
114 |     fn close_step(&mut self, grant: ArtifactStoreOneItemGrant) -> semio_framework_value::OriginalRetirementOutcome {let mut work=0;...
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
    |
    = note: `close_step` from trait: `fn(&mut Self, usize, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
help: add the missing parameter from the trait
    |
114 |     fn close_step(&mut self, grant: ArtifactStoreOneItemGrant, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementOutcome {let mut work=0;let result=(||->Result<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{
    |                                                              +++++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:213)

```text
error[E0053]: method `advance` has an incompatible type for trait
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:213:158
    |
213 | ...body:usize,grant: RetainedCloneGrant) -> Result<RetainedCloneEditStep, ValueError> {
    |                      ^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |
    = note: expected signature `fn(&mut DemoRetainedCloneEditCursor, RetainedCloneRef<'_, _>, &mut DemoSnapshot, RetainedCloneRef<'_, _>, _, &mut RetainedAllocationEffect<'_>) -> Result<_, _>`
               found signature `fn(&mut DemoRetainedCloneEditCursor, RetainedCloneRef<'_, _>, &mut DemoSnapshot, RetainedCloneRef<'_, _>, _, semio_os_store_testing_prelude::RetainedCloneGrant) -> Result<_, _>`
help: change the parameter type to match the trait
    |
213 -     fn advance(&mut self, base: RetainedCloneRef<'_, DemoSnapshot>, post: &mut DemoSnapshot, mutation: RetainedCloneRef<'_, DemoMutation>, body:usize,grant: RetainedCloneGrant) -> Result<RetainedCloneEditStep, ValueError> {
213 +     fn advance(&mut self, base: RetainedCloneRef<'_, DemoSnapshot>, post: &mut DemoSnapshot, mutation: RetainedCloneRef<'_, DemoMutation>, body:usize,grant: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneEditStep, ValueError> {
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:271)

```text
error[E0053]: method `close_step` has an incompatible type for trait
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:271:37
    |
271 |     fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
    |                                     ^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |
    = note: expected signature `fn(&mut DemoRetainedCloneEditCursor, &mut RetainedAllocationEffect<'_>) -> Result<_, _>`
               found signature `fn(&mut DemoRetainedCloneEditCursor, semio_os_store_testing_prelude::RetainedCloneGrant) -> Result<_, _>`
help: change the parameter type to match the trait
    |
271 -     fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
271 +     fn close_step(&mut self, grant: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:396)

```text
error[E0053]: method `advance` has an incompatible type for trait
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:396:163
    |
396 | ...'_>)->Result<ArtifactStoreOneItemPreparationStep,ValueError> {
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `OriginalReceivingPrimary`, found `JsonBorrowError`
    |
    = note: expected signature `fn(&mut ProbedRetainedClonePreparation, _, ArtifactStoreOneItemGrant, &mut NativeDecodeControl<'_>) -> Result<_, OriginalReceivingPrimary>`
               found signature `fn(&mut ProbedRetainedClonePreparation, _, ArtifactStoreOneItemGrant, &mut NativeDecodeControl<'_>) -> Result<_, JsonBorrowError>`
help: change the output type to match the trait
    |
396 -     fn advance(&mut self,body:usize,grant:ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<ArtifactStoreOneItemPreparationStep,ValueError> {
396 +     fn advance(&mut self,body:usize,grant:ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<semio_os_store_testing_prelude::ArtifactStoreOneItemPreparationStep, OriginalReceivingPrimary> {
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:406)

```text
error[E0053]: method `close_step` has an incompatible type for trait
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:406:35
    |
406 |     fn close_step(&mut self,grant:ArtifactStoreOneItemGrant)->Result<RetainedCloneStep,ValueError> {
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `ArtifactStoreOneItemGrant`
    |
    = note: expected signature `fn(&mut ProbedRetainedClonePreparation, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
               found signature `fn(&mut ProbedRetainedClonePreparation, semio_os_store_testing_prelude::ArtifactStoreOneItemGrant) -> Result<semio_os_store_testing_prelude::RetainedCloneStep, JsonBorrowError>`
help: change the parameter type to match the trait
    |
406 -     fn close_step(&mut self,grant:ArtifactStoreOneItemGrant)->Result<RetainedCloneStep,ValueError> {
406 +     fn close_step(&mut self,grant:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError> {
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:395)

```text
error[E0046]: not all trait items implemented, missing: `has_pending_receiving_recovery`, `pending_receiving_demand`, `pending_receiving_recovery`, `finish_receiving_recovery`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌈️bin-03/📦️packages/🦀️rust/../../🔬️unit/🧳️retained-clone-preparation-fixtures/🦀️.rs:395:1
    |
395 | impl ArtifactStoreOneItemPreparation<DemoSnapshot, DemoMutation> for ProbedRetainedClonePreparation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `has_pending_receiving_recovery`, `pending_receiving_demand`, `pending_receiving_recovery`, `finish_receiving_recovery` in implementation
    |
    = help: implement the missing item: `fn has_pending_receiving_recovery(&self) -> bool { todo!() }`
    = help: implement the missing item: `fn pending_receiving_demand(&self) -> std::option::Option<RetirementDemand> { todo!() }`
    = help: implement the missing item: `fn pending_receiving_recovery(&mut self) -> std::option::Option<NativeRecoveryLoan<'_>> { todo!() }`
    = help: implement the missing item: `fn finish_receiving_recovery(&mut self, _: usize, _: &mut NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkOutcome<semio_os_store_testing_prelude::RetainedCloneProgress, OriginalReceivingPrimary> { todo!() }`
```
