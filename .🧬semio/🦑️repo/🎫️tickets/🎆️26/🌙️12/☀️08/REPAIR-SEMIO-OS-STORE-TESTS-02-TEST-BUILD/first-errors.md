# 🩹 First Errors of `semio-os-store-tests-02` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:139)

```text
error[E0050]: method `close_step` has 2 parameters but the declaration in trait `semio_os_store_testing_prelude::ErasedSnapshotRetirement::close_step` has 3
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:139:19
    |
139 |     fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRe...
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
    |
    = note: `close_step` from trait: `fn(&mut Self, usize, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
help: add the missing parameter from the trait
    |
139 |     fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
    |                                                                                              ++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:204)

```text
error[E0050]: method `retire_owned` has 3 parameters but the declaration in trait `retire_owned` has 4
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:204:21
    |
204 |     fn retire_owned(&self, value: (), grant: RetainedCloneGrant) -> semio_framework_value::RetainedWorkOutcome<(Box<dyn ErasedSnaps...
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
    |
    = note: `retire_owned` from trait: `fn(&Self, &mut std::option::Option<T>, &mut RetainedAllocationEffect<'_>, FactoryProducerReply<'reply, (dyn semio_os_store_testing_prelude::ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure>`
help: add the missing parameter from the trait
    |
204 |     fn retire_owned(&self, value: (), grant: RetainedCloneGrant, reply: FactoryProducerReply<'reply, (dyn semio_os_store_testing_prelude::ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>) -> semio_framework_value::RetainedWorkOutcome<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress), (semio_framework_value::OriginalRetirementFailure, ())> {
    |                                                                ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:202)

```text
error[E0046]: not all trait items implemented, missing: `retire_owned_demands`, `recover_retire_owned`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:202:1
    |
202 | impl semio_framework_value::ArtifactOwnedValueRetirementFactory<()> for UnitFactory {fn retire_owned_work_demand(&self,_:&())->Resu...
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `retire_owned_demands`, `recover_retire_owned` in implementation
    |
    = help: implement the missing item: `fn retire_owned_demands(&self, _: &()) -> Result<RetirementDemand, JsonBorrowError> { todo!() }`
    = help: implement the missing item: `fn recover_retire_owned(&self, _: &mut std::option::Option<()>, _: &mut RetainedAllocationEffect<'_>, _: FactoryProducerReply<'reply, (dyn semio_os_store_testing_prelude::ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { todo!() }`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:257)

```text
error[E0050]: method `close_step` has 2 parameters but the declaration in trait `semio_os_store_testing_prelude::ErasedSnapshotRetirement::close_step` has 3
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:257:19
    |
257 |     fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRe...
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
    |
    = note: `close_step` from trait: `fn(&mut Self, usize, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
help: add the missing parameter from the trait
    |
257 |     fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
    |                                                                                              ++++++++++++++++++++++++++++++++++++++++++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:933)

```text
error[E0609]: no field `result` on type `Result<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:933:69
    |
933 | ...   assert_eq!(answer.expect("returned read admission receipt").result.unwrap().progress().retained_capacity_bytes, ReturnedSnaps...
    |                                                                   ^^^^^^ unknown field
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:63)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:63:19
    |
 63 |         hydration.close_step(semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
    |                   ^^^^^^^^^^-------------------------------------------------------------
    |                             ||
    |                             |expected `usize`, found `RetainedCloneGrant`
    |                             argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
 63 -         hydration.close_step(semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
 63 +         hydration.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap();
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:63)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:63:91
   |
63 |         hydration.close_step(semio_framework_value::testing::physical_test_close_grant()).result.unwrap();
   |                                                                                           ^^^^^^ unknown field
   |
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pb4613/debug/build/semio-os-store-tests-02/f81e4458ee848cb4/out/semio_os_store_tests_02-f81e4458ee848cb4.long-type-9632874349382570719.txt'
   = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:80)

```text
error[E0599]: no method named `as_ptr` found for reference `&ArtifactGenesisPack` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌆️bin-02/📦️packages/🦀️rust/../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🔬️unit/🦀️.rs:80:58
   |
80 |     let pack_identity = hydration.pack.as_ref().unwrap().as_ptr();
   |                                                          ^^^^^^ method not found in `&ArtifactGenesisPack`
```
