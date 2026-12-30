# Editor menu ownership and completion layout

## Keeping actions in the correct pane

A pending 3D request could show after Escape, an outside press, loss of focus or disabling the requester. A delivered menu survived window, surface and controller changes. The [world cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/⌨️menu-key/ownership.json) reproduced all eight failures. The 3D host now uses the [shared request handler](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/🟦️.ts) and opens the keyboard selection directly. Pointer gestures still pick the object before asking for its actions.

The handler clears visible items on owner changes and on replacement requests, and cancels pending requests when focus moves outside their target. Block lists use the same request sequence for local row actions and asynchronous background actions. Tables, file lists, text, canvas, boards, maps, all three graph renderers, paint, ink, trees and review surfaces now share this cleanup. The map releases its menu items on close. The [pane cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️tree-menu/🧪️tests/panes.json) and [mounted checks](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️tree-menu/🧪️tests/panes.test.tsx) exercise visible, pending and superseded requests. The checks include a focus round trip and a successful action after replacement.

The [ordinary table](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📊️Table/🟦️.tsx) and [windowed grid](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx) both use the same unmodified activation rule as drawing surfaces. The keyboard cases uncovered six ordinary table failures and five grid failures. The [selection test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/🟦️.tsx) now measures the distance from row 12 to row 902 using the actual header pitch, and checks the return to row 12 without stealing focus. Its previous assertion expected the two distinct rows to share a scroll offset.

## Completion layout

The [completion list](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🔤️completions-rename-and-menu/choices.tsx) renders in a shared frame with a separate scrolling area, outside the drawing pointer layer. It stays in the pane, chooses the side of the caret that fits, keeps the active option in view, and lets the textarea retain focus. A blur closes the list. The original implementation clipped three layouts and left two selected options outside the viewport. The [Chromium check](completion-browser.cjs) passed all four [geometry cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🔤️completions-rename-and-menu/🧪️tests/choices.json) at widths from 136 to 420 pixels. It also checked a 122 × 88 resize without re-rendering, option contact, selection, and pointer activation. This exercises the extracted component with the shared theme. It does not exercise a live WebAssembly editing session or a screen reader.

## Paint retries

The [editing schema](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🎚️editing/🧬️schema/🔣️.json), Rust and TypeScript scene records, raster editor and paint host carry the magic eraser’s contiguity setting. The host now supplies fill tolerance to the pixel editor. The [retry cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/fill-retry.json) check that changed settings cancel obsolete retries and unrelated changes preserve a fill. Ajv validated the fixtures. A streamed stroke identifies its own action when recording its resend style.

## Checks

| Suite | Passed |
| --- | ---: |
| 3D world | 574 |
| Canvas | 589 |
| Pane context, grid and window routing | 366 |
| Graph overlays | 311 |
| Paint | 287 |
| Board | 204 |
| Ink | 164 |
| Window menus | 80 |
| Review and pane integration | 80 |
| Text windows | 64 |
| Block lists | 36 |

Suites overlap. The [TypeScript check](paint-ownership-types.cjs) reported zero diagnostics across 208 selected files in a 4,619-file program. The DOM runner logs warnings for unsupported canvas contexts, React test updates and duplicate Three.js loads. Chromium measured the actual completion list.

## Pending native checks

The original Puzzle and retained-record invocations failed because their package membership changed. Separate runs now target the 3D Puzzle and framework workspaces. The original overlay and projection run failed to compile a test-only recipient that no longer exists. The [test funding helper](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🎟️work/🧪️tests/📥️bank/🦀️.rs) now lends the existing shared construction and work authorities from a persistent finite bank, keeping heap observation around each turn. The replacement run includes the affected receive tests, projection and overlay checks, and the paint scene round trip. The rendering and window routing checks also remain live. Completion requires checking the actual results of all five runs.

Previous findings are in [review input](review-input.md).
