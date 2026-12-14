# 🩹 First Errors of `semio-s-artifact-procedural-2d-editor-config` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T09:59:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml --jobs 4 -p semio-s-artifact-procedural-2d-editor-config -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-editor-presence -p semio-s-artifact-procedural-2d-editor-panels -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-terminology -p semio-s-artifact-procedural-2d-retained-provisional -p semio-s-artifact-procedural-2d-editor-transient -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-generation2d-pdf-export -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-mut-generations -p semio-s-artifact-procedural-2d-mut-document -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-mut-widgets`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:7)

```text
error[E0599]: no method named `diff` found for enum `Generation2dConfigMutation` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:7:28
   |
 7 |     let forward = mutation.diff(&base).into_parts().0;
   |                            ^^^^ method not found in `Generation2dConfigMutation`
   |
  ::: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/📦️packages/🦀️rust/../../❄️reference/🦀️.rs:6:5
   |
 6 |  fn diff(&self,base:&P)->MutationOutcome<Self::ReferenceDiff>;
   |     ---- the method is available for `Generation2dConfigMutation` here
   |
  ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📦️packages/🦀️rust/../../🦀️.rs:99:1
   |
99 | pub enum Generation2dConfigMutation {
   | ----------------------------------- method `diff` not found for this enum
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `ColdMutation` which provides `diff` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::protocol::ColdMutation;
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:45)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:45:97
   |
45 | ..._eq!(<Generation2dConfigMutation as semio_framework_value::FromValue>::from_value(parsed).expect("the historical literal decodes"...
   |         ---------------------------------------------------------------------------- ^^^^^^ expected `DslValue`, found `Value`
   |         |
   |         arguments to this function are incorrect
   |
note: associated function defined here
  --> 🧰️framework/🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🦀️.rs:53:8
   |
53 |     fn from_value(value: DslValue) -> Result<Self, ValueError>;
   |        ^^^^^^^^^^
```
