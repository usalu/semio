# Editor tools, window utilities and surface input

## Editor and window ownership

The [focus hook](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎮️focus-and-input/🟦️.tsx) was copying utility choices between panes whenever a utility group matched a mode name. The mounted test reproduced the failure on two model panes and a UV pane. Entering paint replaced all three choices with brush. The shell now uses [initial window declarations](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🟦️.ts) on first admission only. Existing registers, including a deliberate clear, survive mode and focus changes. The app tool stays available across the editor. See the [portable cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎮️focus-and-input/🧪️tests/utility-scope.json) and [React harness](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎮️focus-and-input/🧪️tests/utility-scope.test.ts).

The [input funnel](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts) updates the addressed tool cell and [publishes the tool to that editor](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts) even when focus moves. Only a focused interaction advances the tutorial. Commands retain their program address. Utility and action dispatch retain the issuing window. Late [interaction results](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/interaction-target.ts) must still belong to the same live source.

The [selection store](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts) separates shell roots, programs and windows. A pick is shared within its document. Hover, active utility and armed pane stay local. The [interpreter](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx) subscribes to the owner selected by its shell. A primary replacement preserves mounted guests. Browser reopening follows the owning program. The [portable overlay cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/overlay-roots.json) cover independent roots, nested program names, closed sources and focus changes.

## Closing and replacing editors

The [ownership resolver](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/program-owner.ts) matches the longest live namespace. Removing paint keeps paint::detail intact. Reusing an ID with a different app, plugin or instance retires its previous workspace, selection, utility generations and action state. The [roster effect](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎮️focus-and-input/🎯️focused-program-and-introduction/🟦️.tsx) handles this at commit so a later [document refresh](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🔶️document-services/🟦️.ts) cannot erase user input made since replacement. The [reducers](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts) and active-window cleanup use the same ownership rule.

## Surface controls

* The [terrain compass](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/🪧️control/🟦️.tsx) uses the declared map keys for labels and keyboard input. The missing shortcut table had sent the entire 3D surface into its error boundary. [English and German tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/🪧️control/🧪️tests/views.test.tsx) check every button and key, including a reserved chord and a foreign target.
* The [paint surface](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx) associates queued presses with their pointer. Losing capture removes that pointer’s queued input. A foreign cancellation leaves the pan active, and release removes ownership before capture loss can reenter. See the [pointer sequences](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/canvas-pointer-owner.json). Rendering continues on unchanged frames without reparsing identical [progress reports](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/render-progress-replay.json).
* The [import store](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.ts) rejects cancellation through detached controls and drops stale previews without forwarding cancellation to a new owner. See the [document cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🧪️tests/🔣️.json). The [paint feedback row](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🚦️render-feedback/🟦️.tsx) uses the shared control boundary once.
* The [actor dispatch](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts) owns admission once. A one-action capacity test exercises the public reservation and catches a second admission.

## Shared borders and overflow

The [document list](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🟦️.tsx) keeps its heading and close button in place while the documents scroll. Open and rename share an edge. Escape and submit return focus to the edited document. [Transient notices](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx) start at the navbar boundary. The message and foldable detail list can scroll together while the action and dismiss buttons remain visible. The [opening view](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🟦️.tsx) keeps its progress against the top of the surface.

The first Chromium run measured 2,494 pixels of content stretching past the footer of a 420-pixel dialog. The outer [shared scroll row](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx) had prevented vertical shrinkage. It now yields height to fixed siblings. Horizontal toolbars retain their height. The [browser test](surface-rows-browser.cjs) mounts the real dialog and notice with local storage and scheduling ports stubbed. It checks the [portable layout cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/surface-rows.json), opens details, scrolls to the end and verifies focus after cancelling rename.

| Viewport | Document viewport | Notice viewport | Gap between document controls |
| --- | --- | --- | --- |
| 1,100 × 700 | 362 px | 394 px | 0 px |
| 320 × 480 touch | 212 px | 262 px | 0 px |
| 800 × 350 touch | 134 px | 184 px | 0 px |

All six document and notice layouts kept their footer at the content edge with no horizontal overflow or page scroll. The [opening progress area](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/opening-progress.tsx) also passed all three viewport checks with a 1,200-character unbroken label. End scrolled the progress area while the outer page stayed at zero. Its heights were 420, 288 and 210 pixels respectively. The mounted test reproduced and then verified the fix for scroll keys incorrectly announcing a blocked edit. The separate dynamic scroll, hub list and scrolled border checks also passed. The [3D drag hook](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🟦️.ts) now gets the same live selection as pointer release, keeping read-only surfaces out of catalogue drops.

## 2D outline, replacement prompts and imports

The [2D outline](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx) opens against the measured window chrome. Its options and page controls use shared edges. A long hint gets its own scroll area, capped at three lines. The 800 × 350 browser case exposed a list squeezed down to 14 pixels. With the cap it has 118 pixels. The desktop and phone cases have 348 and 196 pixels. Each reached the last option with End, kept the pager gap at zero and stayed inside the window. The [mounted test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🌳️outline/🟦️.tsx) verifies that paging focuses the list and sends the declared page action.

The [document replacement prompt](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.tsx) starts on Cancel, announces save errors, and returns to Cancel after a failed attempt. The [save guard](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/owner.ts) compares the document revision as well as the instance and document identifiers. A cancelled replacement and a cancelled file transfer both prevent delivery.

An unresolved WebP import prevented two editor suites from loading. The [orientation reader](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📷️picture-import/🧭️webp-orientation/🟦️.ts) skips unrelated chunks, respects the declared RIFF extent, and reads only the needed TIFF directory. The [pixel cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📷️picture-import/🧫️fixtures/orientation.json) compare the eight canvas transforms with Sharp. The range test skips a 256 KiB odd-sized chunk and rejects metadata beyond the declared extent.

## Verification

These test runs overlap. Their counts are separate.

| Check | Result |
| --- | --- |
| Mode, tool, command, utility and retirement | 88 passed across 5 files |
| Overlay, interpreter and browser documents | 46 passed across 4 files |
| Renderer and shell | 1,004 passed across 48 files |
| World3D | 563 passed across 55 files |
| Paint | 279 passed across 11 files |
| Compass, transfer and pointer cases | 58 passed across 4 files |
| Documents, notices and opening overlay | 42 passed across 4 files |
| Shared rows, scrolling and window chrome | 137 passed across 10 files |
| Canvas, board, ink and input order | 589 passed across 52 files |
| Input lifetime and replacement | 154 passed across 14 files |
| Picture imports and orientation | 24 Bun tests passed across 2 files |
| TypeScript | 166 selected sources in a 4,577-file program, zero diagnostics in the selection |
| Browser document storage | 23 Bun tests passed |
| Publication and actor storage | 28 Vitest and 35 Bun tests passed |

Vitest emitted duplicate Three.js, jsdom canvas and React act warnings. These checks do not establish native or visual parity on every target.

## Native checks in progress

The native retries exposed missing [projection work functions](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/⏱️projection-work/🦀️.rs) and a missing [document replay window](../../../../../../../🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/📦️document/🪟️window/🦀️.rs). The projection paths use checked costs for nested values and map keys. The borrowed wire range retains the original identity and absolute offsets. The existing Ajv, Lodash and Node Buffer oracle passed three wire ranges. The Puzzle workspace lock was refreshed through the repository lock operation after the locked build refused a stale dependency graph. Native results remain pending. The separate runtime action test passed in Cargo, but its wrapper refused post-build compiler partition custody on this machine.

Previous work includes [dynamic scrolling and acknowledgements](dynamic-scroll.md).
