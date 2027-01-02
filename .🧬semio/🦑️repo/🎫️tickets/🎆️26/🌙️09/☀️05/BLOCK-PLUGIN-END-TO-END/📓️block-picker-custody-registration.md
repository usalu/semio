# Block picker custody registration

`🌎️hub/🧩️compositions/🧱️block/🦀️.rs::plugin` is the authoritative production PluginBuilder; `🧩️component/🦀️.rs` exports it. It now declares exact picker custody for Block3D editor `block3d-world` and Block5D editor `block5d-board` and `block5d-world`, all for `openImportBrep`. No published receipt capability or WIT ABI is enabled.

The 5D editor documents its context menu as shared by both windows and offers `openImportBrep` when nothing is targeted (`✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:259–295`). The framework window action resolver exposes unclaimed app actions to each window; PluginBuilder validates that each declared action is offered by the named window before assembly.

The neutral `🌎️hub/🧩️compositions/🧱️block/🧪️tests/🔬️surface/picker-custody.json` enumerates the exact three rows. The added native composition test compares the actual assembled descriptor extras against that fixture. Independent Ajv validation against the existing descriptor schema passed the fixture and rejected duplicate and wrong-version rows (run 20270101T163747436Z-97465-0wbsfk). Native execution has not been verified: the managed test-file dry run itself waited for host capacity and was cancelled before admission. A fresh guest and browser build remain necessary for mounted proof.
