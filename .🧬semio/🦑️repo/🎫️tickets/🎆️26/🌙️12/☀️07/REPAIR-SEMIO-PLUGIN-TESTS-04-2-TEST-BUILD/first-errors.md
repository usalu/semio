# 🩹 First Errors of `semio-plugin-tests-04-2` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:08Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:13)

```text
error[E0432]: unresolved import `semio_plugin_testing_instance_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:13:5
   |
13 | use semio_plugin_testing_instance_laws::{assert_registered_ingest_idempotent, assert_registered_ingest_idempotent_with_members, asse...
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_testing_instance_laws`
   |
help: there is a crate or module with a similar name
   |
13 - use semio_plugin_testing_instance_laws::{assert_registered_ingest_idempotent, assert_registered_ingest_idempotent_with_members, assert_two_registered_instances_converge, assert_two_registered_instances_converge_with_members, assert_undo_redo_round_trip};
13 + use semio_plugin_testing_laws::{assert_registered_ingest_idempotent, assert_registered_ingest_idempotent_with_members, assert_two_registered_instances_converge, assert_two_registered_instances_converge_with_members, assert_undo_redo_round_trip};
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/🦀️.rs:16)

```text
error[E0432]: unresolved import `semio_plugin_testing_instance_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-transaction/🦀️.rs:16:5
   |
16 | use semio_plugin_testing_instance_laws::{assert_proposes_transaction, assert_transaction_commits_as_one_edit, assert_transaction_rol...
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_testing_instance_laws`
   |
help: there is a crate or module with a similar name
   |
16 - use semio_plugin_testing_instance_laws::{assert_proposes_transaction, assert_transaction_commits_as_one_edit, assert_transaction_rollback_leaves_state_untouched};
16 + use semio_plugin_testing_laws::{assert_proposes_transaction, assert_transaction_commits_as_one_edit, assert_transaction_rollback_leaves_state_untouched};
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:202)

```text
error[E0050]: method `step` has 2 parameters but the declaration in trait `semio_framework_job::InteractiveJob::step` has 3
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:202:17
    |
202 |     fn step<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow...
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
    |
    = note: `step` from trait: `fn(&'a mut Self, &mut StepContext<'_>, &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a>`
help: add the missing parameter from the trait
    |
202 |     fn step<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>, return_claim: &mut OriginalJobReturnClaim<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
    |                                                                            +++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:325)

```text
error[E0277]: the trait bound `dummy::mutations::DummyMutation: ArtifactPersistedOperation` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:325:21
    |
325 |     type Mutation = DummyMutation;
    |                     ^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `ArtifactPersistedOperation` is not implemented for `dummy::mutations::DummyMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/../../🧪️testing/🧬️mutation-fixtures/🎲️dummy/🧬️mutations/🦀️.rs:10:1
    |
 10 | pub(crate) enum DummyMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the trait `ArtifactPersistedOperation` is implemented for `SurfaceMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🦀️.rs:160:20
    |
160 |  ($operation:ty)=>{impl $crate::lifted_prepared_operation_wire::ArtifactPersistedOperation for $operation{
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-fixture/../🧬️mutation-fixtures-surface/../../🧪️testing/🧬️mutation-fixtures/🪟️surface/🧬️mutations/🦀️.rs:39:1
    |
 39 | semio_os_kernel::artifact_persisted_encoded_binary_operation!(SurfaceMutation);
    | ------------------------------------------------------------------------------ in this macro invocation
note: required by a bound in `semio_plugin_decl_app::ArtifactApp::Mutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:417:74
    |
417 | ...For<Self::Snapshot> + store::ArtifactPersistedOperation + Clone + ::protocol::ColdMutation<Self::Snapshot> + protocol::SemanticM...
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactApp::Mutation`
    = note: this error originates in the macro `semio_os_kernel::artifact_persisted_encoded_binary_operation` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:325)

```text
error[E0277]: the trait bound `dummy::mutations::DummyMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:325:21
    |
325 |     type Mutation = DummyMutation;
    |                     ^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `dummy::mutations::DummyMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/../../🧪️testing/🧬️mutation-fixtures/🎲️dummy/🧬️mutations/🦀️.rs:10:1
    |
 10 | pub(crate) enum DummyMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the following other types implement trait `OpBinaryReceiving`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/📦️pack-value/🦀️.rs:271:54
    |
271 |  ($operation:ty $(, tagged_key = $protocol:expr)?)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                                                      |
    |                                                      `InteractionConfigMutation`
    |                                                      `SpaceHistoryMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs:14:20
    |
 14 |  ($operation:ty)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                    |
    |                    `NoConfigMutation`
    |                    `SurfaceMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🕳️empty-lanes/🦀️.rs:88:1
    |
 88 | semio_os_kernel::original_ordinal_operation_receiving!(NoConfigMutation);
    | ------------------------------------------------------------------------ in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-fixture/../🧬️mutation-fixtures-surface/../../🧪️testing/🧬️mutation-fixtures/🪟️surface/🧬️mutations/🦀️.rs:38:1
    |
 38 | dsl::original_ordinal_operation_receiving!(SurfaceMutation);
    | ----------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/🧬️mutations/🦀️.rs:59:1
    |
 59 | semio_os_dsl::original_pack_value_operation_receiving!(InteractionConfigMutation);
    | --------------------------------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️schema/../🚪️io/💾️binary/🧬️mutations/🦀️.rs:18:1
    |
 18 | semio_os_dsl::original_pack_value_operation_receiving!(SpaceHistoryMutation);
    | ---------------------------------------------------------------------------- in this macro invocation
    = note: required for `<DummyApp as ArtifactApp>::Mutation` to implement `StoreMutationFor<<DummyApp as ArtifactApp>::Snapshot>`
note: required by a bound in `semio_plugin_decl_app::ArtifactApp::Mutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:417:20
    |
417 |     type Mutation: ::semio_os_kernel::StoreMutationFor<Self::Snapshot> + store::ArtifactPersistedOperation + Clone + ::protocol::Co...
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactApp::Mutation`
    = note: this error originates in the macro `semio_os_kernel::original_ordinal_operation_receiving` which comes from the expansion of the macro `semio_os_dsl::original_pack_value_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:357)

```text
error[E0277]: the trait bound `dummy::mutations::DummyMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:357:5
    |
357 |     fn build_document_store_disposer() -> Option<Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `dummy::mutations::DummyMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/../../🧪️testing/🧬️mutation-fixtures/🎲️dummy/🧬️mutations/🦀️.rs:10:1
    |
 10 | pub(crate) enum DummyMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the following other types implement trait `OpBinaryReceiving`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/📦️pack-value/🦀️.rs:271:54
    |
271 |  ($operation:ty $(, tagged_key = $protocol:expr)?)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                                                      |
    |                                                      `InteractionConfigMutation`
    |                                                      `SpaceHistoryMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs:14:20
    |
 14 |  ($operation:ty)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                    |
    |                    `NoConfigMutation`
    |                    `SurfaceMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🕳️empty-lanes/🦀️.rs:88:1
    |
 88 | semio_os_kernel::original_ordinal_operation_receiving!(NoConfigMutation);
    | ------------------------------------------------------------------------ in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-fixture/../🧬️mutation-fixtures-surface/../../🧪️testing/🧬️mutation-fixtures/🪟️surface/🧬️mutations/🦀️.rs:38:1
    |
 38 | dsl::original_ordinal_operation_receiving!(SurfaceMutation);
    | ----------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/🧬️mutations/🦀️.rs:59:1
    |
 59 | semio_os_dsl::original_pack_value_operation_receiving!(InteractionConfigMutation);
    | --------------------------------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️schema/../🚪️io/💾️binary/🧬️mutations/🦀️.rs:18:1
    |
 18 | semio_os_dsl::original_pack_value_operation_receiving!(SpaceHistoryMutation);
    | ---------------------------------------------------------------------------- in this macro invocation
    = note: required for `dummy::mutations::DummyMutation` to implement `StoreMutationFor<dummy::DummySnapshot>`
note: required by a bound in `ArtifactStore`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🗒️draft-config-store-and-checkpoint-identity/🦀️.rs:15:15
    |
 12 | pub struct ArtifactStore<P, Mutation>
    |            ------------- required by a bound in this struct
...
 15 |     Mutation: semio_os_spr::StoreMutationFor<P>,
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
    = note: this error originates in the macro `semio_os_kernel::original_ordinal_operation_receiving` which comes from the expansion of the macro `semio_os_dsl::original_pack_value_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/./../../🔨️modules/🏪️store/🎲️space-members-macro/🦀️.rs:28)

```text
error[E0277]: the trait bound `dummy::mutations::DummyMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:500:1
    |
500 | / store::space_members! {
501 | |     native_producer:&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
502 | |     history_limits:semio_os_kernel::os_store::HistoryReadLimits{file_bytes:67108864,frame_body_bytes:1048576,records:8192,maximum...
503 | |     maximum_history_allocation_bytes:8388608,
...   |
507 | | }
    | |_^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `dummy::mutations::DummyMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/../../🧪️testing/🧬️mutation-fixtures/🎲️dummy/🧬️mutations/🦀️.rs:10:1
    |
 10 | pub(crate) enum DummyMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the following other types implement trait `OpBinaryReceiving`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/📦️pack-value/🦀️.rs:271:54
    |
271 |  ($operation:ty $(, tagged_key = $protocol:expr)?)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                                                      |
    |                                                      `InteractionConfigMutation`
    |                                                      `SpaceHistoryMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs:14:20
    |
 14 |  ($operation:ty)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                    |
    |                    `NoConfigMutation`
    |                    `SurfaceMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🕳️empty-lanes/🦀️.rs:88:1
    |
 88 | semio_os_kernel::original_ordinal_operation_receiving!(NoConfigMutation);
    | ------------------------------------------------------------------------ in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-fixture/../🧬️mutation-fixtures-surface/../../🧪️testing/🧬️mutation-fixtures/🪟️surface/🧬️mutations/🦀️.rs:38:1
    |
 38 | dsl::original_ordinal_operation_receiving!(SurfaceMutation);
    | ----------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/🧬️mutations/🦀️.rs:59:1
    |
 59 | semio_os_dsl::original_pack_value_operation_receiving!(InteractionConfigMutation);
    | --------------------------------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️schema/../🚪️io/💾️binary/🧬️mutations/🦀️.rs:18:1
    |
 18 | semio_os_dsl::original_pack_value_operation_receiving!(SpaceHistoryMutation);
    | ---------------------------------------------------------------------------- in this macro invocation
    = note: required for `dummy::mutations::DummyMutation` to implement `StoreMutationFor<dummy::DummySnapshot>`
note: required by a bound in `ArtifactStore`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🗒️draft-config-store-and-checkpoint-identity/🦀️.rs:15:15
    |
 12 | pub struct ArtifactStore<P, Mutation>
    |            ------------- required by a bound in this struct
...
 15 |     Mutation: semio_os_spr::StoreMutationFor<P>,
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
    = note: this error originates in the macro `store::space_members` which comes from the expansion of the macro `semio_os_dsl::original_pack_value_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 8 (🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/./../../🔨️modules/🏪️store/🎲️space-members-macro/🦀️.rs:32)

```text
error[E0277]: the trait bound `dummy::mutations::DummyMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/🦀️.rs:500:1
    |
500 | / store::space_members! {
501 | |     native_producer:&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
502 | |     history_limits:semio_os_kernel::os_store::HistoryReadLimits{file_bytes:67108864,frame_body_bytes:1048576,records:8192,maximum...
503 | |     maximum_history_allocation_bytes:8388608,
...   |
507 | | }
    | |_^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `dummy::mutations::DummyMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧶️tests-04-2/../../🪝️mounts/🧵️wp7-instance-tier2/🧪️test-hosts/⚖️testing-laws/🧱️unit-1/../../../../../🧪️tests/🧬️mutation-fixtures/../🧬️mutation-fixtures-dummy/../../🧪️testing/🧬️mutation-fixtures/🎲️dummy/🧬️mutations/🦀️.rs:10:1
    |
 10 | pub(crate) enum DummyMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the following other types implement trait `OpBinaryReceiving`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/📦️pack-value/🦀️.rs:271:54
    |
271 |  ($operation:ty $(, tagged_key = $protocol:expr)?)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                                                      |
    |                                                      `InteractionConfigMutation`
    |                                                      `SpaceHistoryMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs:14:20
    |
 14 |  ($operation:ty)=>{impl $crate::original_receiving::OpBinaryReceiving for $operation{
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |                    |
    |                    `NoConfigMutation`
    |                    `SurfaceMutation`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🕳️empty-lanes/🦀️.rs:88:1
    |
 88 | semio_os_kernel::original_ordinal_operation_receiving!(NoConfigMutation);
    | ------------------------------------------------------------------------ in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-fixture/../🧬️mutation-fixtures-surface/../../🧪️testing/🧬️mutation-fixtures/🪟️surface/🧬️mutations/🦀️.rs:38:1
    |
 38 | dsl::original_ordinal_operation_receiving!(SurfaceMutation);
    | ----------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/🧬️mutations/🦀️.rs:59:1
    |
 59 | semio_os_dsl::original_pack_value_operation_receiving!(InteractionConfigMutation);
    | --------------------------------------------------------------------------------- in this macro invocation
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️schema/../🚪️io/💾️binary/🧬️mutations/🦀️.rs:18:1
    |
 18 | semio_os_dsl::original_pack_value_operation_receiving!(SpaceHistoryMutation);
    | ---------------------------------------------------------------------------- in this macro invocation
    = note: required for `dummy::mutations::DummyMutation` to implement `StoreMutationFor<dummy::DummySnapshot>`
note: required by a bound in `InitialMemberStoreOpen`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs:94:8
    |
 89 | pub struct InitialMemberStoreOpen<F, P, M, C>
    |            ---------------------- required by a bound in this struct
...
 94 |     M: semio_os_spr::StoreMutationFor<P>,
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `InitialMemberStoreOpen`
    = note: this error originates in the macro `store::space_members` which comes from the expansion of the macro `semio_os_dsl::original_pack_value_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```
