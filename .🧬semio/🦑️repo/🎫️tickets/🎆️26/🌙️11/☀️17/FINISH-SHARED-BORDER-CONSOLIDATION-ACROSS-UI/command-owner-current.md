# App command ownership in the native palette

A WGPU palette command uses live focus to select an instance only when that instance matches the declared command owner. The declaration still selects the correct app when another app has focus. A command with an explicit pane scopes its input to that mounted pane before any file action or guest dispatch. Malformed, retired, and foreign pane addresses are refused. File commands retain the selected app instance when handed to the native picker path.

A command chosen from an idle pane’s Search uses the source pane and its validated instance even if another instance has focus. Its provenance accompanies the view and does not add a domain argument. Staged argument buffers are still keyed by command address in the native shell. Two instances of the same app may therefore expose the same draft, which needs separate treatment.

## Verification

- Eight browser cases passed, including captured controls, same-app focus, distinct app ownership, and explicit source panes.
- Six decisions from the production Rust owner selection matched a SQLite oracle. The full WGPU dispatch test is queued, including malformed, retired, and foreign pane addresses.
- Four changed Rust sources parsed.
- With the mesh import restored, the previously blocked React requested-utility suite passed all six tests. The standalone detached case also passed. [World3d repair](world-skin-current.md)

## Sources

- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧩️session-and-topology/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧩️session-and-topology/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/⌨️staging/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/⌨️staging/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-panel-anchor-model/🪟️spawned-documents-and-host-panel/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-panel-anchor-model/🪟️spawned-documents-and-host-panel/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/captured-program.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/captured-program.test.ts)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/command-program.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🧪️tests/command-program.json)
- [palette-command-oracle.py](palette-command-oracle.py)
