# Staged command and action forms

The native shell uses one section-header toolbar for Execute and Reset in both staged forms. The Actions toolbar moves with its own category and stays in the header when the form's body is folded. Command forms open immediately when expanded, like Actions forms. Their remaining commands get an open, localized section that can be folded independently. Hidden arguments stay out of both renderers' visible forms.

Native tree header controls reach the header edge with no inter-button gap. The section title clips against the toolbar's measured width. Browser Actions panes have one vertical scroll owner, so the form and results scroll together.

## Verification

- Chromium with the real stylesheet passed at pane widths of 220, 300 and 480 px in English and German. Both buttons shared an edge and were hittable at their centers. Hidden fields stayed out of the pane, and only the pane scrolled.
- Eleven changed Rust sources parsed. Repo discovered the native shared-seam, action form and command form tests. Their results are pending. The invocation reported that a snapshot promotion was already in flight.
- Puzzle 2D compiled through the earlier build failures and stopped at ten stale test errors. The Puzzle worker corrected those tests and is waiting for the native lane after Lowpoly.

## Sources

- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧾️panel-records/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧾️panel-records/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧰️window-actions-and-commands/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧰️window-actions-and-commands/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🧪️tests/🥼️staged-form/🟦️.test.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🧪️tests/🥼️staged-form/🟦️.test.tsx)
- [🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📐️flex/🌊️flow-style/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📐️flex/🌊️flow-style/🦀️.rs)
- [🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🌲️retained-tree-node-painting/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🌲️retained-tree-node-painting/🦀️.rs)
- [🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-flex-unit/🦀️.rs)
