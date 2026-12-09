# 🩹 First Errors of `semio-os-store-durable-group-tests` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/📔️fake-journal-and-map-assembly-fixtures/🦀️.rs:101)

```text
error[E0050]: method `close_step` has 2 parameters but the declaration in trait `semio_os_store_testing_prelude::ErasedSnapshotRetirement::close_step` has 3
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/📔️fake-journal-and-map-assembly-fixtures/🦀️.rs:101:19
    |
101 |     fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRe...
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
    |
    = note: `close_step` from trait: `fn(&mut Self, usize, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
help: add the missing parameter from the trait
    |
101 |     fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> { let grant = effect.grant();
    |                                                                                              ++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🗺️map-assembly-and-decision-laws/🦀️.rs:413)

```text
error[E0050]: method `close_step` has 2 parameters but the declaration in trait `semio_os_store_testing_prelude::ErasedSnapshotRetirement::close_step` has 3
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🗺️map-assembly-and-decision-laws/🦀️.rs:413:23
    |
413 | ...   fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::Original...
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
    |
    = note: `close_step` from trait: `fn(&mut Self, usize, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_os_store_testing_prelude::RetainedCloneStep, OriginalRetirementFailure>`
help: add the missing parameter from the trait
    |
413 |         fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {Ok(RetainedCloneStep::Complete(Default::default()))})(); semio_framework_value::RetirementPollExit::settle(effect, result) }
    |                                                                                                  ++++++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:370)

```text
error[E0277]: the trait bound `CountedOp: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:370:23
    |
370 | fn settle(store: &mut ArtifactStore<DemoSnapshot, CountedOp>) {
    |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `CountedOp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:253:1
    |
253 | struct CountedOp(DemoMutation, Option<&'static str>);
    | ^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `CountedOp` to implement `StoreMutationFor<semio_os_store_testing_fixtures::DemoSnapshot>`
note: required by a bound in `semio_os_store_testing_doubles::store::ArtifactStore`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/📦️packages/🦀️rust/../../🗄️store/🦀️.rs:37:15
    |
 34 | pub struct ArtifactStore<P, Mutation>(pub semio_os_store_engine::lifted_store::ArtifactStore<P, Mutation>, pub Option<fn(&mut semio...
    |            ------------- required by a bound in this struct
...
 37 |     Mutation: semio_os_spr::StoreMutationFor<P>;
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:395)

```text
error[E0277]: the trait bound `CountedOp: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:395:25
    |
395 | fn counted_view(store: &ArtifactStore<DemoSnapshot, CountedOp>) -> (Option<i32>, usize, Vec<Option<semio_framework_diagnostic::Seve...
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `CountedOp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:253:1
    |
253 | struct CountedOp(DemoMutation, Option<&'static str>);
    | ^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `CountedOp` to implement `StoreMutationFor<semio_os_store_testing_fixtures::DemoSnapshot>`
note: required by a bound in `semio_os_store_testing_doubles::store::ArtifactStore`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/📦️packages/🦀️rust/../../🗄️store/🦀️.rs:37:15
    |
 34 | pub struct ArtifactStore<P, Mutation>(pub semio_os_store_engine::lifted_store::ArtifactStore<P, Mutation>, pub Option<fn(&mut semio...
    |            ------------- required by a bound in this struct
...
 37 |     Mutation: semio_os_spr::StoreMutationFor<P>;
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:402)

```text
error[E0277]: the trait bound `CountedOp: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:402:34
    |
402 | async fn drive_local(store: &mut ArtifactStore<DemoSnapshot, CountedOp>) -> (usize, Result<(), VcsError>) {
    |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `CountedOp`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs:253:1
    |
253 | struct CountedOp(DemoMutation, Option<&'static str>);
    | ^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `CountedOp` to implement `StoreMutationFor<semio_os_store_testing_fixtures::DemoSnapshot>`
note: required by a bound in `semio_os_store_testing_doubles::store::ArtifactStore`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/📦️packages/🦀️rust/../../🗄️store/🦀️.rs:37:15
    |
 34 | pub struct ArtifactStore<P, Mutation>(pub semio_os_store_engine::lifted_store::ArtifactStore<P, Mutation>, pub Option<fn(&mut semio...
    |            ------------- required by a bound in this struct
...
 37 |     Mutation: semio_os_spr::StoreMutationFor<P>;
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs:217)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs:217:129
    |
217 | ...nt, _) = semio_os_store_space_member::lifted_store::SpaceMember::retire_snapshot_read_erased(store, &mut read, birth).unwrap_or_...
    |             -----------------------------------------------------------------------------------                   ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |             |
    |             arguments to this function are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/👥️space-member/📦️packages/🦀️rust/../../📥️lifted/🏪️store/👥️space-member-trait/🦀️.rs:88:8
    |
 88 |     fn retire_snapshot_read_erased(&mut self, snapshot: &mut Option<ErasedSnapshotRead>, effect: &mut semio_framework_value::Retain...
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs:220)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs:220:32
    |
220 | ...if matches!(retirement.close_step(semio_framework_value::testing::physical_test_close_grant()).result.expect("erased group read ...
    |                           ^^^^^^^^^^-------------------------------------------------------------
    |                                     ||
    |                                     |expected `usize`, found `RetainedCloneGrant`
    |                                     argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:155:8
    |
155 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
220 -         if matches!(retirement.close_step(semio_framework_value::testing::physical_test_close_grant()).result.expect("erased group read retirement remains infallible"), semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
220 +         if matches!(retirement.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.expect("erased group read retirement remains infallible"), semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs:220)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🧰️group-outcome-and-store-fixtures/🦀️.rs:220:104
    |
220 | ...   if matches!(retirement.close_step(semio_framework_value::testing::physical_test_close_grant()).result.expect("erased group re...
    |                                                                                                      ^^^^^^ unknown field
    |
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pb4613/debug/build/semio-os-store-durable-group-tests/a886bb3ff646406a/out/semio_os_store_durable_group_tests-a886bb3ff646406a.long-type-9488747048600117734.txt'
    = note: consider using `--verbose` to print the full type name to the console
```
