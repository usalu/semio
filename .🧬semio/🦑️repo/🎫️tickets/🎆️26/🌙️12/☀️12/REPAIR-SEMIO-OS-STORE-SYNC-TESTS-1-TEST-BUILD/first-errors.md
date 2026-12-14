# 🩹 First Errors of `semio-os-store-sync-tests-1` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T19:44:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-codec-factory -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🤝️hub-hello-bootstrap-and-receive-laws/🦀️.rs:478)

```text
error[E0277]: the trait bound `sync_tests::DemoMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🤝️hub-hello-bootstrap-and-receive-laws/🦀️.rs:478:55
    |
478 | async fn receive_under_fixture_identity(session: &mut SyncSession<DemoSnapshot, DemoMutation>, envelope: MutationEnvelope) -> Resul...
    |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `sync_tests::DemoMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              RetainedTextMutation
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `sync_tests::DemoMutation` to implement `StoreMutationFor<sync_tests::DemoSnapshot>`
note: required by a bound in `SyncSession`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/📦️packages/🦀️rust/../../🌉️wire-bridge-sync-session-and-presence-heartbeat/🦀️.rs:130:15
    |
127 | pub struct SyncSession<P, Mutation>
    |            ----------- required by a bound in this struct
...
130 |     Mutation: semio_os_spr::StoreMutationFor<P>,
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `SyncSession`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:240)

```text
error[E0277]: the trait bound `sync_tests::DemoMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:240:78
    |
240 |     ONCE.call_once(|| register_document_codec(artifact_codec::<DemoSnapshot, DemoMutation>("demo/v1")).expect("register demo codec"));
    |                                                                              ^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `sync_tests::DemoMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              RetainedTextMutation
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
note: required by a bound in `artifact_codec`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🏭️factory/📦️packages/🦀️rust/../../📥️lifted/🏪️store/🦀️.rs:61:213
    |
 58 | ...fn artifact_codec<P, Mutation>(schema: impl Into<String>) -> ArtifactCodec
    |       -------------- required by a bound in this function
...
 61 | ...Mutation: Clone + semio_os_spr::ColdMutation<P> + self::Mutation<P> + PartialEq + ToValue + FromValue + OpText + OpBinary + semio_framework_value::retirement::RetireOwned + Sync + ArtifactCanonicalJsonTree + pack::OpBinaryReceiving,
    |                                                                                                                                                                                                                    ^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `artifact_codec`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🤝️hub-hello-bootstrap-and-receive-laws/🦀️.rs:487)

```text
error[E0599]: the method `receive` exists for mutable reference `&mut SyncSession<sync_tests::DemoSnapshot, sync_tests::DemoMutation>`, but its trait bounds were not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🤝️hub-hello-bootstrap-and-receive-laws/🦀️.rs:487:26
    |
487 |     let result = session.receive(envelope, &mut identity).await;
    |                          ^^^^^^^ method cannot be called due to unsatisfied trait bounds
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ---------------------------- doesn't satisfy `_: StoreMutationFor<DemoSnapshot>` or `sync_tests::DemoMutation: OpBinaryReceiving`
    |
    = note: the following trait bounds were not satisfied:
            `sync_tests::DemoMutation: OpBinaryReceiving`
            which is required by `sync_tests::DemoMutation: StoreMutationFor<sync_tests::DemoSnapshot>`
note: the trait `OpBinaryReceiving` must be implemented
   --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:22:1
    |
 22 | pub trait OpBinaryReceiving: OpBinary + semio_framework_value::retirement::RetireOwned {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:360)

```text
error[E0277]: the trait bound `sync_tests::DemoMutation: StoreMutationFor<sync_tests::DemoSnapshot>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:360:71
    |
360 | ... = semio_os_store_test_support::plain_test_store(create_document_envelope::<DemoSnapshot, DemoMutation>(&fixture.schema, &fixture.document_id, DemoSnapshot { n: 0 }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).a...
    |       --------------------------------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |       |
    |       required by a bound introduced by this call
    |
help: the trait `OpBinaryReceiving` is not implemented for `sync_tests::DemoMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              RetainedTextMutation
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `sync_tests::DemoMutation` to implement `StoreMutationFor<sync_tests::DemoSnapshot>`
note: required by a bound in `plain_test_store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧰️test-support/📦️packages/🦀️rust/../../🦀️.rs:665:54
    |
662 | pub async fn plain_test_store<P, Mutation>(envelope: ArtifactEnvelope<P, Mutation>) -> ArtifactStore<P, Mutation>
    |              ---------------- required by a bound in this function
...
665 |         Mutation: Sync + ArtifactCanonicalJsonTree + semio_os_spr::StoreMutationFor<P>,
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `plain_test_store`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:360)

```text
error[E0277]: the trait bound `sync_tests::DemoMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:360:25
    |
360 | ... = semio_os_store_test_support::plain_test_store(create_document_envelope::<DemoSnapshot, DemoMutation>(&fixture.schema, &fixture.document_id, DemoSnapshot { n: 0 }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).aw...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `sync_tests::DemoMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              RetainedTextMutation
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `sync_tests::DemoMutation` to implement `StoreMutationFor<sync_tests::DemoSnapshot>`
note: required by a bound in `plain_test_store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧰️test-support/📦️packages/🦀️rust/../../🦀️.rs:665:54
    |
662 | pub async fn plain_test_store<P, Mutation>(envelope: ArtifactEnvelope<P, Mutation>) -> ArtifactStore<P, Mutation>
    |              ---------------- required by a bound in this function
...
665 |         Mutation: Sync + ArtifactCanonicalJsonTree + semio_os_spr::StoreMutationFor<P>,
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `plain_test_store`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:360)

```text
error[E0277]: the trait bound `sync_tests::DemoMutation: OpBinaryReceiving` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:360:260
    |
360 | ...::binary::genesis::ArtifactPackGenesisProducer)).await;
    |                                                     ^^^^^ unsatisfied trait bound
    |
help: the trait `OpBinaryReceiving` is not implemented for `sync_tests::DemoMutation`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `OpBinaryReceiving`:
              RetainedTextMutation
              SeverityMutation
              SpaceHistoryMutation
              TimestampedMutation
              ValidatedMutation
              semio_os_store_testing_fixtures::demo::DemoMutation
    = note: required for `sync_tests::DemoMutation` to implement `StoreMutationFor<sync_tests::DemoSnapshot>`
note: required by a bound in `plain_test_store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧰️test-support/📦️packages/🦀️rust/../../🦀️.rs:665:54
    |
662 | pub async fn plain_test_store<P, Mutation>(envelope: ArtifactEnvelope<P, Mutation>) -> ArtifactStore<P, Mutation>
    |              ---------------- required by a bound in this function
...
665 |         Mutation: Sync + ArtifactCanonicalJsonTree + semio_os_spr::StoreMutationFor<P>,
    |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `plain_test_store`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:361)

```text
error[E0599]: the method `attach_backbone` exists for struct `ArtifactStore<DemoSnapshot, DemoMutation>`, but its trait bounds were not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:361:15
    |
361 |         store.attach_backbone(Backbones::Channel(channels.channel_backbone)).await.expect("attach");
    |               ^^^^^^^^^^^^^^^ method cannot be called on `ArtifactStore<DemoSnapshot, DemoMutation>` due to unsatisfied trait bounds
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ---------------------------- doesn't satisfy `_: StoreMutationFor<DemoSnapshot>` or `sync_tests::DemoMutation: OpBinaryReceiving`
    |
    = note: the following trait bounds were not satisfied:
            `sync_tests::DemoMutation: OpBinaryReceiving`
            which is required by `sync_tests::DemoMutation: StoreMutationFor<sync_tests::DemoSnapshot>`
note: the trait `OpBinaryReceiving` must be implemented
   --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:22:1
    |
 22 | pub trait OpBinaryReceiving: OpBinary + semio_framework_value::retirement::RetireOwned {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p074b4/debug/build/semio-os-store-sync-tests-1/ed3346fc30ac25f2/out/semio_os_store_sync_tests_1-ed3346fc30ac25f2.long-type-2272371897995987104.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:401)

```text
error[E0599]: the method `tick` exists for struct `ArtifactStore<DemoSnapshot, DemoMutation>`, but its trait bounds were not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/🦀️.rs:401:19
    |
401 |             store.tick().await.expect("tick");
    |                   ^^^^ method cannot be called on `ArtifactStore<DemoSnapshot, DemoMutation>` due to unsatisfied trait bounds
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🍰️bin-1/📦️packages/🦀️rust/../../../🔬️unit/🧸️demo-snapshot-diff-and-mutation-fixtures/🦀️.rs:126:1
    |
126 | pub(super) enum DemoMutation {
    | ---------------------------- doesn't satisfy `_: StoreMutationFor<DemoSnapshot>` or `sync_tests::DemoMutation: OpBinaryReceiving`
    |
    = note: the following trait bounds were not satisfied:
            `sync_tests::DemoMutation: OpBinaryReceiving`
            which is required by `sync_tests::DemoMutation: StoreMutationFor<sync_tests::DemoSnapshot>`
note: the trait `OpBinaryReceiving` must be implemented
   --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:22:1
    |
 22 | pub trait OpBinaryReceiving: OpBinary + semio_framework_value::retirement::RetireOwned {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p074b4/debug/build/semio-os-store-sync-tests-1/ed3346fc30ac25f2/out/semio_os_store_sync_tests_1-ed3346fc30ac25f2.long-type-2272371897995987104.txt'
    = note: consider using `--verbose` to print the full type name to the console
```
