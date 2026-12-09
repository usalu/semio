# 🩹 First Errors of `semio-os-store-tests-06` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🧬️replica-identity-genesis-and-actor-ownership-laws/🦀️.rs:222)

```text
error[E0422]: cannot find struct, variant or union type `PersistedDocumentHydrationIdentity` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🧬️replica-identity-genesis-and-actor-ownership-laws/🦀️.rs:222:24
    |
222 | ...   let expected = PersistedDocumentHydrationIdentity { id: original.envelope().id.clone(), dialect: original.envelope().dialect....
    |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
    |
  5 + use crate::persisted_document_hydration::PersistedDocumentHydrationIdentity;
    |
  5 + use semio_os_store_testing_prelude::persisted_document_hydration::PersistedDocumentHydrationIdentity;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🧬️replica-identity-genesis-and-actor-ownership-laws/🦀️.rs:282)

```text
error[E0422]: cannot find struct, variant or union type `PersistedDocumentHydrationIdentity` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🧬️replica-identity-genesis-and-actor-ownership-laws/🦀️.rs:282:220
    |
282 | ...), history, {let declared=expected;PersistedDocumentHydrationIdentity{id:declared.artifact_id,dialect:Some(declared.dialect)}}, ...
    |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
    |
  5 + use crate::persisted_document_hydration::PersistedDocumentHydrationIdentity;
    |
  5 + use semio_os_store_testing_prelude::persisted_document_hydration::PersistedDocumentHydrationIdentity;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🪙️retained-backing-and-terminal-cursor-demand-laws/🦀️.rs:125)

```text
error[E0425]: cannot find type `RetainedAllocationEffect` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🪙️retained-backing-and-terminal-cursor-demand-laws/🦀️.rs:125:42
    |
125 | ...   fn close_step(&mut self, _: &mut RetainedAllocationEffect<'_>) -> ArtifactEnvelopeClosePoll { RetainedWorkPoll::Complete(Reta...
    |                                        ^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
    |
  5 + use protocol::RetainedAllocationEffect;
    |
  5 + use semio_framework_value::RetainedAllocationEffect;
    |
  5 + use semio_framework_value_native_owned::RetainedAllocationEffect;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🪙️retained-backing-and-terminal-cursor-demand-laws/🦀️.rs:125)

```text
error[E0433]: cannot find type `RetainedWorkPoll` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🪙️retained-backing-and-terminal-cursor-demand-laws/🦀️.rs:125:103
    |
125 | ..._>) -> ArtifactEnvelopeClosePoll { RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Defau...
    |                                       ^^^^^^^^^^^^^^^^ use of undeclared type `RetainedWorkPoll`
    |
help: consider importing one of these enums
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
    |
  5 + use protocol::RetainedWorkPoll;
    |
  5 + use semio_framework_value::RetainedWorkPoll;
    |
  5 + use semio_framework_value_native_owned::RetainedWorkPoll;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🪙️retained-backing-and-terminal-cursor-demand-laws/🦀️.rs:125)

```text
error[E0422]: cannot find struct, variant or union type `RetainedWorkOutcome` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🪙️retained-backing-and-terminal-cursor-demand-laws/🦀️.rs:125:130
    |
125 | ...opeClosePoll { RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), wor...
    |                                              ^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
    |
  5 + use protocol::RetainedWorkOutcome;
    |
  5 + use semio_framework_job_payload::RetainedWorkOutcome;
    |
  5 + use semio_framework_value::RetainedWorkOutcome;
    |
  5 + use semio_framework_value_native_owned::RetainedWorkOutcome;
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🎟️registry-generation-grant-coverage-and-decode-fault-laws/🦀️.rs:63)

```text
error[E0425]: cannot find type `RetainedAllocationEffect` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🎟️registry-generation-grant-coverage-and-decode-fault-laws/🦀️.rs:63:45
   |
63 |         fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->ArtifactEnvelopeClosePoll {
   |                                             ^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
   |
 5 + use protocol::RetainedAllocationEffect;
   |
 5 + use semio_framework_value::RetainedAllocationEffect;
   |
 5 + use semio_framework_value_native_owned::RetainedAllocationEffect;
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🎟️registry-generation-grant-coverage-and-decode-fault-laws/🦀️.rs:64)

```text
error[E0433]: cannot find type `RetainedWorkPoll` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🎟️registry-generation-grant-coverage-and-decode-fault-laws/🦀️.rs:64:88
   |
64 | ...f.owner.step(effect) else { return RetainedWorkPoll::Pending { work: effect.performed_work() } };
   |                                       ^^^^^^^^^^^^^^^^ use of undeclared type `RetainedWorkPoll`
   |
help: consider importing one of these enums
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
   |
 5 + use protocol::RetainedWorkPoll;
   |
 5 + use semio_framework_value::RetainedWorkPoll;
   |
 5 + use semio_framework_value_native_owned::RetainedWorkPoll;
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🎟️registry-generation-grant-coverage-and-decode-fault-laws/🦀️.rs:64)

```text
error[E0433]: cannot find type `RetainedWorkPoll` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🎟️registry-generation-grant-coverage-and-decode-fault-laws/🦀️.rs:64:17
   |
64 | ...   let RetainedWorkPoll::Complete(turn)=self.owner.step(effect) else { return RetainedWorkPoll::Pending { work: effect.performed_...
   |           ^^^^^^^^^^^^^^^^ use of undeclared type `RetainedWorkPoll`
   |
help: consider importing one of these enums
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
   |
 5 + use protocol::RetainedWorkPoll;
   |
 5 + use semio_framework_value::RetainedWorkPoll;
   |
 5 + use semio_framework_value_native_owned::RetainedWorkPoll;
   |
```
