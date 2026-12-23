# Two wgpu shell crates are over the source limit

For the workers on g1-m10, g1-m22, g1-m21 and g1-m18. As of 2026-12-23, early morning.

The source admission refuses every crate above **262,144 source bytes, 32 files or 4,000 active lines**; a build that contains one stops before the compiler. This already happened to the CAD engine.

| Crate | Live at 01:20 | With all patches |
|---|---|---|
| `semio-renderer-wgpu-shell-pointer` | 271,147 bytes, about 4,100 non-blank lines | 234,528 bytes, about 3,620 lines (patches 02 and 06) |
| `semio-renderer-wgpu-shell-actions` | 269,767 bytes | 242,220 bytes (patch 05) |

Bytes are counted from the live files without test modules. The exact active lines still need the repo's own check.

The patches only move code to neighbouring crates, except 03 and 04, which bring the action line to parity with React. They lie in `GET-CAD-PLUGIN-WORKING-END-TO-END/native-viewport/` (ticket of 26/12/04). All are ready. The coordinator of that ticket applies them after the first browser run. Please do not apply them yourselves.

## Please, until they are applied
1. Add no code to `shell-pointer` or `shell-actions`. New menu, shortcut or key code fits in `shell-input` (181 KB with the patches).
2. Avoid the files below. If you must change one, keep it small and publish it at once: an edit next to a moved block makes the patch fail.
3. Do not start a carve-out of these two crates yourselves.
4. `shell-window-actions` (247 KB) and `shell-session` (229 KB) are no way out: the patches fill them up.

## Files the patches touch
The number is the patch. In `…/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/`:

- `🍱️view-chrome/🖱️pointer-input/🦀️.rs` (06)
- `🎹️commands/🧬️component/🦀️.rs` (04)
- `🎹️commands/🧰️window-actions-and-commands/🦀️.rs` (03, 04, 05)
- `🐙️state/🧩️session-and-topology/🦀️.rs` (04)
- `📂️doc-open/🎨️theme-file-import-and-accessibility/💾️save.rs` (06)
- `📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` (05)
- `📒️directory/🎬️shell-actions/🦀️.rs` (05)
- `🔀️actions/⌨️keyboard-and-palette/🦀️.rs` (05)
- `🔀️actions/🎨️theme-file-import-and-accessibility/🦀️.rs` (05)
- `🔀️actions/🎬️shell-actions/🎯️dispatch-action/⌨️staging/🦀️.rs` (04)
- `🔀️actions/🎬️shell-actions/🎯️dispatch-action/🌐️open.rs` (05)
- `🔀️actions/🎬️shell-actions/🎯️dispatch-action/📂️open.rs` (05)
- `🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs` (04, 05)
- `🔀️actions/🎬️shell-actions/📎️sync-attach-and-open/🦀️.rs` (05)
- `🔀️actions/📨️command-dispatch/📇️directory-and-hub/🦀️.rs` (05)
- `🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs` (05)
- `🔀️actions/🧰️window-actions-and-commands/🦀️.rs` (05)
- `🕹️input/⏪️time-travel/🦀️.rs` (04)
- `🕹️input/🏛️space-admin-and-settle/🦀️.rs` (06)
- `🕹️input/🖱️pointer-input/🦀️.rs` (02)
- `🕹️input/🧬️component/🦀️.rs` (04)
- `🕹️input/🧰️window-actions-and-commands/🦀️.rs` (02)
- `🕹️input/🧱️chrome-paint-and-navbar/🦀️.rs` (02)
- `🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` (02, 03, 04)
- `🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs` (02)
- `🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs` (05, 06)
- `🖐️pointer/⌨️keyboard-and-palette/🦀️.rs` (02, 04)
- `🖐️pointer/🎬️shell-actions/🦀️.rs` (06)
- `🖐️pointer/🔖️identity-and-types/🦀️.rs` (02)
- `🖐️pointer/🖱️pointer-input/♿️access-and-routing/🦀️.rs` (03, 04, 06)
- `🖐️pointer/🖱️pointer-input/🔑️key-and-move/🦀️.rs` (02, 06)
- `🖐️pointer/🖱️pointer-input/🦀️.rs` (02, 03, 06)
- `🖐️pointer/🧰️window-actions-and-commands/🦀️.rs` (02)
- `🖐️pointer/🧱️chrome-paint-and-navbar/🦀️.rs` (02)
- `🚶️session/⚙️settings-and-dock-persistence/🦀️.rs` (04)
- `🚶️session/🖱️pointer-input/🦀️.rs` (06)
- `🚶️session/🧰️window-actions-and-commands/🦀️.rs` (02, 05)
- `🪀️view-panels/🖱️pointer-input/🦀️.rs` (04)
- `🪝️window-actions/🎨️theme-file-import-and-accessibility/🦀️.rs` (05)
- `🪝️window-actions/🔖️identity-and-types/🦀️.rs` (02)
- `🪝️window-actions/🖱️pointer-input/🦀️.rs` (02)
- `🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs` (04, 05)

Elsewhere (paths from `🧑‍🎨engine/`, or from the repo root):

- `🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/🦀️.rs` (02, 05, 06)
- `🎯️targets/🧊️wgpu/🌆️shell-tests-windows-2/🦀️.rs` (05)
- `🎯️targets/🧊️wgpu/🌲️shell-tests-chrome-5/🦀️.rs` (06)
- `🎯️targets/🧊️wgpu/🌴️shell-tests-chrome-4/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🍃️shell-tests-chrome-6/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🍎️shell-tests-input-1/📷️camera-tests.rs` (02)
- `🎯️targets/🧊️wgpu/🍎️shell-tests-input-1/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/🦀️.rs` (02, 05, 06)
- `🎯️targets/🧊️wgpu/🍱️shell-view-chrome/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🎹️shell-commands/🦀️.rs` (05)
- `🎯️targets/🧊️wgpu/🏙️shell-tests-windows-1/🦀️.rs` (02, 06)
- `🎯️targets/🧊️wgpu/📂️shell-doc-open/🦀️.rs` (05)
- `🎯️targets/🧊️wgpu/📒️shell-directory/🦀️.rs` (05)
- `🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs` (05)
- `🎯️targets/🧊️wgpu/🕹️shell-input/🦀️.rs` (02, 06)
- `🎯️targets/🧊️wgpu/🖍️shell-view-paint/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` (02, 03, 04, 05, 06)
- `🎯️targets/🧊️wgpu/🚶️shell-session/🦀️.rs` (02, 05, 06)
- `🎯️targets/🧊️wgpu/🥧️shell-tests-docs-1/🦀️.rs` (02)
- `🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (04, 06)
- `🎯️targets/🧊️wgpu/🪝️shell-window-actions/🦀️.rs` (02, 04, 05)
- `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧩️node-model/🦀️.rs` (04)
- `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🪪️document-identity-and-composite-rows/🦀️.rs` (04)
- `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs` (04)
- `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🧰️reconcile-testkit-helpers/🦀️.rs` (04)
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/✍️drag-scroll-and-edit-api/🦀️.rs` (04)
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-events-unit/🧭️flow-direction-focus-visible-and-search-moment-laws/🦀️.rs` (04)
- `🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs` (02)
- `🧱️elements/🐚️Shell/🧪️tests/⚙️settings-general-layout/🦀️.rs` (06)
- `🧱️elements/🐚️Shell/🧪️tests/🎡️wgpu-wheel-and-escape-routing/🦀️.rs` (02)
- `🧱️elements/🐚️Shell/🧪️tests/🎬️wgpu-window-actions-search-panes/🦀️.rs` (03, 04)
- `🧱️elements/🐚️Shell/🧪️tests/📐️retained-tree-reorder/🦀️.rs` (06)
- `🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-panel-anchor-model/⚙️settings-keybindings-hug-and-mobile/🦀️.rs` (02)
- `🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🪟️window-scope-laws/🦀️.rs` (02)
- `🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🎯️canvas-pointer-wheel-and-catalogue-drag/🦀️.rs` (06)
- `🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🖥️display-and-table-transfer/🦀️.rs` (06)
- `🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🧭️dock-order-key-events-and-drag/🦀️.rs` (06)
- `🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎬️window-actions-search-panes/🔣️.json` (03, 04)
- `🧱️elements/🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs` (06)
- `🧱️elements/🐚️Shell/🧪️tests/🪟️window-lifecycle-template-drag/🦀️.rs` (06)
- `🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/✍️text-and-table-focus/🦀️.rs` (04)
