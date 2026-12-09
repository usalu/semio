# 🩹 First Errors of `semio-s-artifact-procedural-3d-set-widget-input` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T15:08:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-editor-unit-tests -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-mode-generate -p semio-s-artifact-procedural-3d-flow-eval-tick -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-delete-selection -p semio-s-artifact-procedural-3d-set-widget-input -p semio-s-artifact-procedural-3d-scale-selection -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-rotate-selection -p semio-s-artifact-procedural-3d-add-widget -p semio-s-artifact-procedural-3d-set-contributions -p semio-s-artifact-procedural-3d-navigate-graph -p semio-s-artifact-procedural-3d-transforms -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-selection -p semio-s-artifact-procedural-3d-editor-presence -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-3d-retained-source-laws -p semio-s-artifact-procedural-3d-terminology`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎚️set-widget-input/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:94)

```text
error[E0608]: cannot index into a value of type `&semio_os_flow::neural_engine::Dictionary`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎚️set-widget-input/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:94:238
   |
94 | ...ctual input mutation retains its neuron")};assert_eq!(params["plane"].to_value(),edited);assert_eq!(applied.host_snapshot.synapse...
   |                                                                ^^^^^^^^^
```
