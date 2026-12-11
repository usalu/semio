# 🩹 First Errors of `semio-s-artifact-writer-writer-tests-2` (tests)

Workspace `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T00:49:29Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml --jobs 1 -p semio-s-artifact-writer-writer-v1 -p semio-s-artifact-writer-writer-typing-fold -p semio-s-artifact-writer-writer-editor -p semio-s-artifact-writer-writer-operations -p semio-s-artifact-writer-writer-tests-2 -p semio-s-artifact-writer-writer-inferences -p semio-s-artifact-writer-writer-schema -p semio-s-artifact-writer-writer-tests -p semio-s-artifact-writer-writer-rename-writer -p semio-s-artifact-writer-writer`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:44)

```text
error[E0050]: method `retire_owned` has 3 parameters but the declaration in trait `retire_owned` has 4
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:44:21
   |
44 |     fn retire_owned(&self, _value: protocol::Edit<WriterMutation>, _grant: RetainedCloneGrant) -> Result<(Box<dyn store::ErasedSnaps...
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `retire_owned` from trait: `fn(&Self, &mut std::option::Option<T>, &mut RetainedAllocationEffect<'_>, FactoryProducerReply<'reply, (dyn ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure>`
help: add the missing parameter from the trait
   |
44 |     fn retire_owned(&self, _value: protocol::Edit<WriterMutation>, _grant: RetainedCloneGrant, reply: FactoryProducerReply<'reply, (dyn ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>) -> Result<(Box<dyn store::ErasedSnapshotRetirement>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, protocol::Edit<WriterMutation>)> {
   |                                                                                              ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:39)

```text
error[E0046]: not all trait items implemented, missing: `retire_owned_work_demand`, `retire_owned_demands`, `recover_retire_owned`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./../../../../../../../../../../../🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs:39:1
   |
39 | impl store::ArtifactOwnedValueRetirementFactory<protocol::Edit<WriterMutation>> for UnusedWriterEditRetirementFactory {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `retire_owned_work_demand`, `retire_owned_demands`, `recover_retire_owned` in implementation
   |
   = help: implement the missing item: `fn retire_owned_work_demand(&self, _: &dsl::Edit<semio_s_artifact_writer_writer_operations::op::WriterMutation>) -> Result<u64, JsonBorrowError> { todo!() }`
   = help: implement the missing item: `fn retire_owned_demands(&self, _: &dsl::Edit<semio_s_artifact_writer_writer_operations::op::WriterMutation>) -> Result<MemberRetirementDemand, JsonBorrowError> { todo!() }`
   = help: implement the missing item: `fn recover_retire_owned(&self, _: &mut std::option::Option<dsl::Edit<semio_s_artifact_writer_writer_operations::op::WriterMutation>>, _: &mut RetainedAllocationEffect<'_>, _: FactoryProducerReply<'reply, (dyn ErasedSnapshotRetirement + 'static), OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { todo!() }`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:23)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:23:36
    |
 23 | ...!(state.advance_publish_one(&mut publication, zero).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance...
    |            ^^^^^^^^^^^^^^^^^^^------------------------ argument #3 of type `&mut MemberNativeDecodeControl<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../🌫️transient-and-interaction-stores/🦀️.rs:238:12
    |
238 |     pub fn advance_publish_one(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>, grant: ArtifactStoreO...
    |            ^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
 23 |             assert!(matches!(state.advance_publish_one(&mut publication, zero, /* &mut MemberNativeDecodeControl<'_> */).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked));
    |                                                                              ++++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:29)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:29:34
    |
 29 |                 let step = state.advance_publish_one(&mut publication, grant).unwrap();
    |                                  ^^^^^^^^^^^^^^^^^^^------------------------- argument #3 of type `&mut MemberNativeDecodeControl<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../🌫️transient-and-interaction-stores/🦀️.rs:238:12
    |
238 |     pub fn advance_publish_one(&mut self, publication: &mut ArtifactEphemeralOneItemPublication<P, Mutation>, grant: ArtifactStoreO...
    |            ^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
 29 |                 let step = state.advance_publish_one(&mut publication, grant, /* &mut MemberNativeDecodeControl<'_> */).unwrap();
    |                                                                             ++++++++++++++++++++++++++++++++++++++++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:34)

```text
error[E0023]: this pattern has 1 field, but the corresponding tuple variant has 2 fields
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:34:113
    |
 34 | ...blication::ArtifactStoreOneItemAdvance::Published(_)) { assert!(publication.acknowledge()); break; }
    |                                                      ^ expected 2 fields, found 1
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📦️packages/🦀️rust/../../🦀️.rs:242:15
    |
242 |     Published(LaneItemReceipt, RetainedCloneProgress),
    |               ---------------  --------------------- tuple variant has 2 fields
    |
help: use `_` to explicitly ignore each field
    |
 34 |                 if matches!(step, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) { assert!(publication.acknowledge()); break; }
    |                                                                                                                  +++
help: use `..` to ignore all fields
    |
 34 -                 if matches!(step, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_)) { assert!(publication.acknowledge()); break; }
 34 +                 if matches!(step, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(..)) { assert!(publication.acknowledge()); break; }
    |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:43)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:43:36
    |
 43 | ...   assert_eq!(publication.close_step(zero).unwrap(), semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default:...
    |                              ^^^^^^^^^^------
    |                                        ||
    |                                        |expected `usize`, found `ArtifactStoreOneItemGrant`
    |                                        argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📤️ephemeral-one-item-publication/🦀️.rs:234:12
    |
234 |     pub fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_va...
    |            ^^^^^^^^^^
help: provide the argument
    |
 43 -             assert_eq!(publication.close_step(zero).unwrap(), semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default()));
 43 +             assert_eq!(publication.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap(), semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default()));
    |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:43)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:43:53
   |
43 | ...n.close_step(zero).unwrap(), semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default()));
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:45)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧩️partial/🦀️.rs:45:35
    |
 45 |                 match publication.close_step(close).unwrap() {
    |                                   ^^^^^^^^^^-------
    |                                             ||
    |                                             |expected `usize`, found `ArtifactStoreOneItemGrant`
    |                                             argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📤️ephemeral-one-item-publication/🦀️.rs:234:12
    |
234 |     pub fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_va...
    |            ^^^^^^^^^^
help: provide the argument
    |
 45 -                 match publication.close_step(close).unwrap() {
 45 +                 match publication.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap() {
    |
```
