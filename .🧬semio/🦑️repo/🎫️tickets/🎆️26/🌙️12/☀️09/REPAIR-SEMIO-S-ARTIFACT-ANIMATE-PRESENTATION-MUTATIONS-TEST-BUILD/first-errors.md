# 🩹 First Errors of `semio-s-artifact-animate-presentation-mutations` (tests)

Workspace `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T07:55:55Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.toml --jobs 1 -p semio-s-artifact-animate-presentation-v1 -p semio-s-artifact-animate-presentation-animation -p semio-s-artifact-animate-presentation-video -p semio-s-artifact-animate-presentation-animate -p semio-s-artifact-animate-presentation-viewer -p semio-s-artifact-animate-presentation-examples -p semio-s-artifact-animate-presentation-inferences -p semio-s-artifact-animate-presentation-tests -p semio-s-artifact-animate-presentation-schema -p semio-s-artifact-animate-presentation-mutations -p semio-s-artifact-animate-presentation-mut-family -p semio-s-artifact-animate-presentation-tile-grid -p semio-s-artifact-animate-presentation -p semio-s-artifact-animate-presentation-host`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:16)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
   = note: required for `OriginalOperationReceiving<PresentationMutation>` to implement `OpBinaryReceivingCursor<PresentationMutation>`
note: required by a bound in `dsl::OpBinaryReceiving::Receiving`
  --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:24:21
   |
24 |     type Receiving: OpBinaryReceivingCursor<Self>;
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OpBinaryReceiving::Receiving`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/79c249de61a3780e/out/semio_s_artifact_animate_presentation_mutations-79c249de61a3780e.long-type-12283847700526698371.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:16)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
note: required by a bound in `dsl::original_receiving::OriginalOperationReceiving`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:40:41
   |
40 | pub struct OriginalOperationReceiving<M:DslOwnedReceivingVariants+BorrowedDslVariants>{
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OriginalOperationReceiving`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/79c249de61a3780e/out/semio_s_artifact_animate_presentation_mutations-79c249de61a3780e.long-type-12283847700526698371.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:17)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
note: required by a bound in `dsl::original_receiving::OriginalOperationReceiving`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:40:41
   |
40 | pub struct OriginalOperationReceiving<M:DslOwnedReceivingVariants+BorrowedDslVariants>{
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OriginalOperationReceiving`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/79c249de61a3780e/out/semio_s_artifact_animate_presentation_mutations-79c249de61a3780e.long-type-12283847700526698371.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:17)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
note: required by a bound in `dsl::original_receiving::OriginalOperationReceiving`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:40:41
   |
40 | pub struct OriginalOperationReceiving<M:DslOwnedReceivingVariants+BorrowedDslVariants>{
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OriginalOperationReceiving`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/79c249de61a3780e/out/semio_s_artifact_animate_presentation_mutations-79c249de61a3780e.long-type-12283847700526698371.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:17)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
note: required by a bound in `dsl::original_receiving::OriginalOperationReceiving::<M>::admit`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:49:8
   |
49 | impl<M:DslOwnedReceivingVariants+BorrowedDslVariants> OriginalOperationReceiving<M>{
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OriginalOperationReceiving::<M>::admit`
...
55 |  pub fn admit(source:&[u8],range:(usize,usize),grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>>{...
   |         ----- required by a bound in this associated function
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/79c249de61a3780e/out/semio_s_artifact_animate_presentation_mutations-79c249de61a3780e.long-type-12283847700526698371.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:49)

```text
error[E0599]: the method `with_original_ordinal_binary_receiving` exists for struct `ArtifactOperationWire<PresentationMutation>`, but its trait bounds were not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:49:14
   |
36 | pub enum PresentationMutation {
   | ----------------------------- doesn't satisfy `_: DslOwnedReceivingVariants`
...
49 |         wire.with_original_ordinal_binary_receiving()
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:40:1
   |
40 | pub struct OriginalOperationReceiving<M:DslOwnedReceivingVariants+BorrowedDslVariants>{
   | -------------------------------------------------------------------------------------- doesn't satisfy `_: Send`
   |
   = note: the following trait bounds were not satisfied:
           `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation: DslOwnedReceivingVariants`
           which is required by `dsl::original_receiving::OriginalOperationReceiving<mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation>: std::marker::Send`
note: the trait `DslOwnedReceivingVariants` must be implemented
  --> 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/📐️model/📦️packages/🦀️rust/../../../🫴️receiving/📥️owned/🧬️contract/🦀️.rs:9:1
   |
 9 | pub trait DslOwnedReceivingVariants:RetireOwned+Sized{type Cursor:OwnedFieldReceiving<Self>;fn receiving_cursor(keyword:&str)->Resul...
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/79c249de61a3780e/out/semio_s_artifact_animate_presentation_mutations-79c249de61a3780e.long-type-2408925916257267732.txt'
   = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:16)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
   = note: required for `OriginalOperationReceiving<PresentationMutation>` to implement `OpBinaryReceivingCursor<PresentationMutation>`
note: required by a bound in `dsl::OpBinaryReceiving::Receiving`
  --> 🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/🦀️.rs:24:21
   |
24 |     type Receiving: OpBinaryReceivingCursor<Self>;
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OpBinaryReceiving::Receiving`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/583c34065fe14320/out/semio_s_artifact_animate_presentation_mutations-583c34065fe14320.long-type-12733339438614646197.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:16)

```text
error[E0277]: the trait bound `PresentationMutation: DslOwnedReceivingVariants` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:46:1
   |
46 | dsl::original_ordinal_operation_receiving!(PresentationMutation);
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `DslOwnedReceivingVariants` is not implemented for `mirror::standards::v1::subsets::any::schema::mutations::component::PresentationMutation`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../🦀️.rs:36:1
   |
36 | pub enum PresentationMutation {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `DslOwnedReceivingVariants`:
             ArtifactBody
             CollectionMutation
             NoConfigMutation
             SpaceMutation
             PresentationConfigMutation
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::DrawNode
             semio_s_artifact_stdio_semio_drawing_snapshot::schema::snapshot::component::PathSegment
             semio_s_artifact_stdio_semio_value_model::schema::snapshot::component::SemioValue
note: required by a bound in `dsl::original_receiving::OriginalOperationReceiving`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/📦️packages/🦀️rust/../../🫴️receiving/🦀️.rs:40:41
   |
40 | pub struct OriginalOperationReceiving<M:DslOwnedReceivingVariants+BorrowedDslVariants>{
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `OriginalOperationReceiving`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/p60b1f/debug/build/semio-s-artifact-animate-presentation-mutations/583c34065fe14320/out/semio_s_artifact_animate_presentation_mutations-583c34065fe14320.long-type-12733339438614646197.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the macro `dsl::original_ordinal_operation_receiving` (in Nightly builds, run with -Z macro-backtrace for more info)
```
