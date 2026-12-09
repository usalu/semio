# 🩹 First Errors of `semio-os-store-sync-tests-2` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T19:16:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode -p semio-os-store-owned-schema-fields -p semio-os-store-command -p semio-os-store-one-item-batch -p semio-os-store-paged-one-item -p semio-os-store-replay-operation -p semio-os-store-replay-post -p semio-os-store-replay -p semio-os-store-replay-authority-tests -p semio-os-store-sync-wasm -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️replay-retirement/🦀️.rs:81)

```text
error[E0407]: method `close_step` is not a member of trait `semio_framework_value::retirement::RetirementCursor`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️replay-retirement/🦀️.rs:81:5
   |
81 | /     fn close_step(&mut self,grant:RetainedCloneGrant)->semio_framework_value::retirement::RetirementStep {
82 | |         use semio_framework_value::retirement::RetirementStep;
83 | |         if self.0.is_none(){return RetirementStep::Complete(0);}
84 | |         if grant.maximum_items==0||grant.maximum_copy_bytes<std::mem::size_of::<FailClosedOp>(){return RetirementStep::BudgetExhau...
...  |
87 | |         RetirementStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<FailClosedOp>(),..Default::...
88 | |     }
   | |_____^ not a member of trait `semio_framework_value::retirement::RetirementCursor`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️replay-retirement/🦀️.rs:96)

```text
error[E0407]: method `retirement` is not a member of trait `semio_framework_value::retirement::RetireOwned`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️replay-retirement/🦀️.rs:96:5
   |
96 |     fn retirement(self)->Box<dyn semio_framework_value::retirement::RetirementCursor>{Box::new(FailClosedOpRetirement(Some(self)))}
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a member of trait `semio_framework_value::retirement::RetireOwned`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:14)

```text
error[E0277]: the trait bound `M: OpBinaryReceiving` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:14:54
   |
14 | pub(super) async fn fixture_author<P, M>(store: &mut ArtifactStore<P, M>, command: ArtifactCommand<M>) -> Result<CommandReceipt, Vcs...
   |                                                      ^^^^^^^^^^^^^^^^^^^ the trait `OpBinaryReceiving` is not implemented for `M`
   |
   = note: required for `M` to implement `StoreMutationFor<P>`
note: required by a bound in `semio_os_store_testing_doubles::store::ArtifactStore`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/📦️packages/🦀️rust/../../🗄️store/🦀️.rs:37:15
   |
34 | pub struct ArtifactStore<P, Mutation>(pub semio_os_store_engine::lifted_store::ArtifactStore<P, Mutation>, pub Option<fn(&mut semio_...
   |            ------------- required by a bound in this struct
...
37 |     Mutation: semio_os_spr::StoreMutationFor<P>;
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
help: consider further restricting type parameter `M` with trait `OpBinaryReceiving`
   |
17 |     M: semio_os_spr::ColdMutation<P> + Clone + ToValue + FromValue + Mutation<P> + OpBinary + OpText + Send + 'static + protocol::OpBinaryReceiving,
   |                                                                                                                       +++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:35)

```text
error[E0277]: the trait bound `M: OpBinaryReceiving` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:35:43
   |
35 | async fn fixture_finalize<P,M>(store:&mut ArtifactStore<P,M>,finished:EditReplayResult<P,M>,finalization:HistoryFinalization)->Resul...
   |                                           ^^^^^^^^^^^^^^^^^^ the trait `OpBinaryReceiving` is not implemented for `M`
   |
   = note: required for `M` to implement `StoreMutationFor<P>`
note: required by a bound in `semio_os_store_testing_doubles::store::ArtifactStore`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/📦️packages/🦀️rust/../../🗄️store/🦀️.rs:37:15
   |
34 | pub struct ArtifactStore<P, Mutation>(pub semio_os_store_engine::lifted_store::ArtifactStore<P, Mutation>, pub Option<fn(&mut semio_...
   |            ------------- required by a bound in this struct
...
37 |     Mutation: semio_os_spr::StoreMutationFor<P>;
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `ArtifactStore`
help: consider further restricting type parameter `M` with trait `OpBinaryReceiving`
   |
36 | where P:Clone+ToValue+FromValue+ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot+Send+Sync+'static,M:Clone+ToValue+FromValue+Mutation<P>+semio_os_spr::ColdMutation<P>+OpBinary+OpText+Send+'static + protocol::OpBinaryReceiving {
   |                                                                                                                                                                                                                 +++++++++++++++++++++++++++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️replay-retirement/🦀️.rs:95)

```text
error[E0046]: not all trait items implemented, missing: `RetirementCursor`, `retirement_seed`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️replay-retirement/🦀️.rs:95:1
   |
95 | impl semio_framework_value::retirement::RetireOwned for FailClosedOp {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `RetirementCursor`, `retirement_seed` in implementation
   |
   = help: implement the missing item: `type RetirementCursor = /* Type */;`
   = help: implement the missing item: `fn retirement_seed(self) -> <Self as RetireOwned>::RetirementCursor { todo!() }`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:26)

```text
error[E0599]: no method named `dispatch` found for mutable reference `&mut semio_os_store_testing_doubles::store::ArtifactStore<P, M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:26:24
   |
26 |     let result = store.dispatch(command, &mut identity).await;
   |                        ^^^^^^^^ method not found in `&mut semio_os_store_testing_doubles::store::ArtifactStore<P, M>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:40)

```text
error[E0599]: no method named `commit_finished_replay` found for mutable reference `&mut semio_os_store_testing_doubles::store::ArtifactStore<P, M>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🧰️supersede-replay-harness-fixtures/🦀️.rs:40:22
   |
40 |     let result=store.commit_finished_replay(finished,finalization,&mut identity).await;
   |                      ^^^^^^^^^^^^^^^^^^^^^^ method not found in `&mut semio_os_store_testing_doubles::store::ArtifactStore<P, M>`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🪢️fold-site-hydration-and-oversize-message-laws/🦀️.rs:145)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/../../../../../🧪️tests/🧪️supersede-replay/🪢️fold-site-hydration-and-oversize-message-laws/🦀️.rs:145:30
    |
145 |         assert_eq!(hydration.close_step(zero).result.unwrap(),RetainedCloneStep::Progress(Default::default()));
    |                              ^^^^^^^^^^------
    |                                        ||
    |                                        |expected `usize`, found `RetainedCloneGrant`
    |                                        argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:156:8
    |
156 |     fn close_step(&mut self,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{RetainedWorkPoll:...
    |        ^^^^^^^^^^
help: provide the argument
    |
145 -         assert_eq!(hydration.close_step(zero).result.unwrap(),RetainedCloneStep::Progress(Default::default()));
145 +         assert_eq!(hydration.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap(),RetainedCloneStep::Progress(Default::default()));
    |
```
