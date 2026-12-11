# 🩹 First Errors of `semio-s-artifact-wfc-3d-set-slot-positions` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T03:07:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-3d-config -p semio-s-artifact-wfc-3d-fill -p semio-s-artifact-wfc-3d-wfc3d -p semio-s-artifact-wfc-3d-transient -p semio-s-artifact-wfc-3d-inferences -p semio-s-artifact-wfc-3d-schema -p semio-s-artifact-wfc-3d-snapshot -p semio-s-artifact-wfc-3d-tests -p semio-s-artifact-wfc-3d-set-slot-positions -p semio-s-artifact-wfc-3d-mutations -p semio-s-artifact-wfc-3d-mut-family -p semio-s-artifact-wfc-3d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:4)

```text
error[E0432]: unresolved import `crate::editor::wfc3d::modes::edit::windows::graph::action`
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:4:57
  |
4 | use crate::editor::wfc3d::modes::edit::windows::graph::{action};
  |                                                         ^^^^^^ no `action` in `mirror::editor::wfc3d::modes::edit::windows::graph`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:31)

```text
error[E0425]: cannot find function `commands` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:31:16
   |
31 |     assert_eq!(commands().len(), 9);
   |                ^^^^^^^^ not found in this scope
   |
help: consider importing one of these functions
   |
 3 + use crate::editor::wfc3d::modes::edit::windows::graph::commands;
   |
 3 + use semio_s_artifact_wfc_3d_schema::editor::wfc3d::modes::edit::windows::graph::commands;
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:38)

```text
error[E0425]: cannot find function `commands` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:38:20
   |
38 |     for command in commands() {
   |                    ^^^^^^^^ not found in this scope
   |
help: consider importing one of these functions
   |
 3 + use crate::editor::wfc3d::modes::edit::windows::graph::commands;
   |
 3 + use semio_s_artifact_wfc_3d_schema::editor::wfc3d::modes::edit::windows::graph::commands;
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:61)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs:61:5
    |
 61 |     render(&TwoSlots, GraphCamera::default(), &["a".into()]).expect("the graph window renders");
    |     ^^^^^^-------------------------------------------------- argument #4 of type `dsl::Locale` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:227:8
    |
227 | pub fn render(view: &impl SlotGraphView, camera: GraphCamera, selection: &[String], locale: semio_ui_locale::Locale) -> UiAssemblyR...
    |        ^^^^^^
help: provide the argument
    |
 61 |     render(&TwoSlots, GraphCamera::default(), &["a".into()], /* dsl::Locale */).expect("the graph window renders");
    |                                                            +++++++++++++++++++
```
