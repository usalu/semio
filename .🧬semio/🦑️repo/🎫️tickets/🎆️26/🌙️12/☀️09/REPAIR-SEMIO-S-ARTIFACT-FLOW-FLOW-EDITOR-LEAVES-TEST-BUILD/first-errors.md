# 🩹 First Errors of `semio-s-artifact-flow-flow-editor-leaves` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:59)

```text
error[E0532]: expected unit struct, unit variant or constant, found tuple variant `semio_plugin::app::ChildEmitPreparationStep::Ready`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:59:13
   |
59 |             semio_plugin::app::ChildEmitPreparationStep::Ready=>{prepared=true;break;},
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:38:5
   |
38 |     Ready(RetainedCloneProgress),
   |     ----- `semio_plugin::app::ChildEmitPreparationStep::Ready` defined here
   |
help: use the tuple variant pattern syntax instead
   |
59 |             semio_plugin::app::ChildEmitPreparationStep::Ready(_)=>{prepared=true;break;},
   |                                                               +++
help: consider importing one of these items instead
   |
 1 + use crate::dsl::ArtifactCodecCatalogStep::Ready;
   |
 1 + use crate::dsl::DocumentArchiveLoadOutcome::Ready;
   |
 1 + use crate::dsl::DocumentArchiveLoadState::Ready;
   |
 1 + use crate::dsl::MemberSnapshotOpenStep::Ready;
   |
   = and 69 other candidates
help: if you import `Ready`, refer to it directly
   |
59 -             semio_plugin::app::ChildEmitPreparationStep::Ready=>{prepared=true;break;},
59 +             Ready=>{prepared=true;break;},
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:60)

```text
error[E0532]: expected unit struct, unit variant or constant, found tuple variant `semio_plugin::app::ChildEmitPreparationStep::Pending`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:60:13
   |
60 |             semio_plugin::app::ChildEmitPreparationStep::Pending=>{},
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:37:5
   |
37 |     Pending(RetainedCloneProgress),
   |     ------- `semio_plugin::app::ChildEmitPreparationStep::Pending` defined here
   |
help: use the tuple variant pattern syntax instead
   |
60 |             semio_plugin::app::ChildEmitPreparationStep::Pending(_)=>{},
   |                                                                 +++
help: consider importing one of these unit variants instead
   |
 1 + use crate::dsl::ArtifactStoreInitializationEditAdmission::Pending;
   |
 1 + use crate::dsl::DocumentArchiveLoadState::Pending;
   |
 1 + use crate::dsl::InsertResult::Pending;
   |
 1 + use crate::dsl::OriginalDependencyStep::Pending;
   |
   = and 130 other candidates
help: if you import `Pending`, refer to it directly
   |
60 -             semio_plugin::app::ChildEmitPreparationStep::Pending=>{},
60 +             Pending=>{},
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:76)

```text
error[E0532]: expected unit struct, unit variant or constant, found tuple variant `semio_plugin::app::ChildEmitPreparationStep::Ready`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:76:13
   |
76 |             semio_plugin::app::ChildEmitPreparationStep::Ready=>{prepared=true;break;},
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:38:5
   |
38 |     Ready(RetainedCloneProgress),
   |     ----- `semio_plugin::app::ChildEmitPreparationStep::Ready` defined here
   |
help: use the tuple variant pattern syntax instead
   |
76 |             semio_plugin::app::ChildEmitPreparationStep::Ready(_)=>{prepared=true;break;},
   |                                                               +++
help: consider importing one of these items instead
   |
 1 + use crate::dsl::ArtifactCodecCatalogStep::Ready;
   |
 1 + use crate::dsl::DocumentArchiveLoadOutcome::Ready;
   |
 1 + use crate::dsl::DocumentArchiveLoadState::Ready;
   |
 1 + use crate::dsl::MemberSnapshotOpenStep::Ready;
   |
   = and 69 other candidates
help: if you import `Ready`, refer to it directly
   |
76 -             semio_plugin::app::ChildEmitPreparationStep::Ready=>{prepared=true;break;},
76 +             Ready=>{prepared=true;break;},
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:77)

```text
error[E0532]: expected unit struct, unit variant or constant, found tuple variant `semio_plugin::app::ChildEmitPreparationStep::Pending`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:77:13
   |
77 |             semio_plugin::app::ChildEmitPreparationStep::Pending=>{},
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:37:5
   |
37 |     Pending(RetainedCloneProgress),
   |     ------- `semio_plugin::app::ChildEmitPreparationStep::Pending` defined here
   |
help: use the tuple variant pattern syntax instead
   |
77 |             semio_plugin::app::ChildEmitPreparationStep::Pending(_)=>{},
   |                                                                 +++
help: consider importing one of these unit variants instead
   |
 1 + use crate::dsl::ArtifactStoreInitializationEditAdmission::Pending;
   |
 1 + use crate::dsl::DocumentArchiveLoadState::Pending;
   |
 1 + use crate::dsl::InsertResult::Pending;
   |
 1 + use crate::dsl::OriginalDependencyStep::Pending;
   |
   = and 130 other candidates
help: if you import `Pending`, refer to it directly
   |
77 -             semio_plugin::app::ChildEmitPreparationStep::Pending=>{},
77 +             Pending=>{},
   |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:87)

```text
error[E0532]: expected unit struct, unit variant or constant, found tuple variant `semio_plugin::app::ChildEmitPreparationStep::Ready`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:87:13
   |
87 |             semio_plugin::app::ChildEmitPreparationStep::Ready=>{prepared=true;break;},
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:38:5
   |
38 |     Ready(RetainedCloneProgress),
   |     ----- `semio_plugin::app::ChildEmitPreparationStep::Ready` defined here
   |
help: use the tuple variant pattern syntax instead
   |
87 |             semio_plugin::app::ChildEmitPreparationStep::Ready(_)=>{prepared=true;break;},
   |                                                               +++
help: consider importing one of these items instead
   |
 1 + use crate::dsl::ArtifactCodecCatalogStep::Ready;
   |
 1 + use crate::dsl::DocumentArchiveLoadOutcome::Ready;
   |
 1 + use crate::dsl::DocumentArchiveLoadState::Ready;
   |
 1 + use crate::dsl::MemberSnapshotOpenStep::Ready;
   |
   = and 69 other candidates
help: if you import `Ready`, refer to it directly
   |
87 -             semio_plugin::app::ChildEmitPreparationStep::Ready=>{prepared=true;break;},
87 +             Ready=>{prepared=true;break;},
   |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:88)

```text
error[E0532]: expected unit struct, unit variant or constant, found tuple variant `semio_plugin::app::ChildEmitPreparationStep::Pending`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:88:13
   |
88 |             semio_plugin::app::ChildEmitPreparationStep::Pending=>{},
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:37:5
   |
37 |     Pending(RetainedCloneProgress),
   |     ------- `semio_plugin::app::ChildEmitPreparationStep::Pending` defined here
   |
help: use the tuple variant pattern syntax instead
   |
88 |             semio_plugin::app::ChildEmitPreparationStep::Pending(_)=>{},
   |                                                                 +++
help: consider importing one of these unit variants instead
   |
 1 + use crate::dsl::ArtifactStoreInitializationEditAdmission::Pending;
   |
 1 + use crate::dsl::DocumentArchiveLoadState::Pending;
   |
 1 + use crate::dsl::InsertResult::Pending;
   |
 1 + use crate::dsl::OriginalDependencyStep::Pending;
   |
   = and 130 other candidates
help: if you import `Pending`, refer to it directly
   |
88 -             semio_plugin::app::ChildEmitPreparationStep::Pending=>{},
88 +             Pending=>{},
   |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:58)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:58:20
    |
 58 |         match emit.prepare_child_one(1,65536).expect("bounded real child preparation"){
    |                    ^^^^^^^^^^^^^^^^^ - ----- unexpected argument #2 of type `{integer}`
    |                                      |
    |                                      expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🦀️.rs:561:12
    |
561 |     pub fn prepare_child_one(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<ChildEmitPreparatio...
    |            ^^^^^^^^^^^^^^^^^
help: remove the extra argument
    |
 58 -         match emit.prepare_child_one(1,65536).expect("bounded real child preparation"){
 58 +         match emit.prepare_child_one(/* &mut RetainedAllocationEffect<'_> */).expect("bounded real child preparation"){
    |
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:61)

```text
error[E0023]: this pattern has 1 field, but the corresponding tuple variant has 2 fields
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔗️connect-media-ports/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../🎭️modes/✏️edit/🛠️tools/✋️drag/🧪️tests/🔬️unit/🦀️.rs:61:66
   |
61 |             semio_plugin::app::ChildEmitPreparationStep::Refused(fault)=>panic!("actual fixture child refused: {}",fault.message),
   |                                                                  ^^^^^ expected 2 fields, found 1
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/../../🛬️lifted/📦️preparation/🦀️.rs:39:13
   |
39 |     Refused(Fault,RetainedCloneProgress),
   |             ----- --------------------- tuple variant has 2 fields
   |
help: use `_` to explicitly ignore each field
   |
61 |             semio_plugin::app::ChildEmitPreparationStep::Refused(fault, _)=>panic!("actual fixture child refused: {}",fault.message),
   |                                                                       +++
```
