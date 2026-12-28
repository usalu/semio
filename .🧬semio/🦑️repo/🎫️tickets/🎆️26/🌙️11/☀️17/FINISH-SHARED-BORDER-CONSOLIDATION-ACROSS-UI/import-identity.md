# Transfer completion and window menu ownership

## Import previews

The [pending transfer store](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.ts) now records the displayed document when the transfer starts. An import begun before the paint surface mounts binds at first observation. A document change hides another document's previews. [The shell](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts) already releases the individual transfer handle on completion, failure or cancellation. The canvas no longer assumes the next loaded layer belongs to the oldest pending import. Raster layer identifiers are created during import and cannot be predicted from the source image's size or name.

The [lifecycle cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🧪️tests/🔣️.json) and [paint host tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🫥️pending-import/🟦️.tsx) exposed four failures, including switching documents before the next render and adding an unrelated layer with the same dimensions. Reverse completion and independent cancellation are covered. The paint test supplies the transfer's completion directly. The file chooser and outcome tests separately exercise the existing shell path. This replaces the arrival-order rule in [the earlier report](import-preview.md).

## Window menus

The [shared menu hook](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/🟦️.ts) addresses the mounted window, watches for dismissal while selection and menu requests are pending, and retires older callbacks when their window, controller, surface or local document owner changes. A new pointer press, window blur or an Escape owned by the originating editor dismisses pending work. Hover and selection callbacks are guarded recursively, including rows added by table, canvas and graph hosts.

Board, map, text editor and diagram fallback requests previously omitted the window. The board and map tests reproduced seven failures. The same mechanism now serves the remaining scene hosts and [interpreted trees](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️tree-menu/🟦️.tsx). Tree actions check the live row key, controller and surface before dispatch. The [tree tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️tree-menu/🧪️tests/window.test.tsx) cover a removed row, replaced controller, Escape and callbacks retained from an older menu. All direct calls to the low-level opener under the renderer elements directory are now inside the shared module.

## Verification

- 52 import and feedback tests, 221 paint tests and 67 targeted window menu tests passed. The focused TypeScript checks covered 10 import and 21 menu sources.
- Wider runs passed 35 block list, 163 ink and input, 555 world and related editor, 587 canvas and related editor, 311 graph and map, and 983 renderer tests. Runs overlap. React reported some updates outside act, duplicate Three.js imports and unavailable simulated canvas contexts. Browser and native host tests have different coverage.
- Native shortcut compilation is still active. The navigation, action, diff and timeline/feed jobs are waiting for capacity. Native runtime behavior, physical input and full cross-platform verification remain open.
