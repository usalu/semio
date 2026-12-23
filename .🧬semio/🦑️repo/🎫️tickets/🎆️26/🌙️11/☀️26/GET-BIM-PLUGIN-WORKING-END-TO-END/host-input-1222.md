# host-input

R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`. All changes are domain-neutral and opt-in: a scene that sets none of the new fields behaves as before, except where "every canvas" is said.

## Contract

World selection JSON (schema `R/🌐️World3dHost/🧬️schema/🧭️engagement/🔣️.json`):

| field | meaning |
| --- | --- |
| `engagementSessionActive` | the armed tool owns presses on the canvas |
| `engagementPlane` `{origin,xAxis,yAxis}` | the host intersects the pointer ray with this plane; a miss or grazing ray sends no position |
| `engagementDrag` | the tool also takes the release (`worldPointerUp`) |
| `engagementOnSelection` | select tool: only a press on an already selected element is the tool's |
| `engagementGesture` | a gesture runs: Escape and Backspace belong to it |
| `engagementCycle` | Tab has a target |

Canvas `meta` layer: `gesture`, `gestureCycle`, `hover` (`false`: no idle moves under select), `selectionIds` (for zoom to selection).

`worldPointerDown/Move/Up` carry `{pane, position, unitsPerPixel, shiftKey, ctrlKey, altKey, metaKey}`. Pick tolerance is pixels times `unitsPerPixel`.

## Keys (React shell, `R/🏛️ShellHost/⌨️gesture-keys`)

- Escape: running gesture gets `canvasEscape` and the tool stays; idle non-select tool gets `canvasEscape` and is disarmed; select with a cycle target gets `canvasEscape`.
- Backspace in a gesture: `gestureBack` if declared, else dropped. Delete is dropped. Neither reaches delete-selection.
- Tab: sent as the bound gesture action (`gestureNext`) only with a drawing surface focused and its cycle flag set, running or not. Otherwise focus navigation.
- Shift+Tab on a drawing surface always moves focus. A `gesturePrevious` binding on Shift+Tab therefore never fires from the canvas.
- Ordinary text fields (panels, search, dialogs) are never affected by Tab.
- The window's typed entry line (`[data-slot="search"]`), while a gesture runs or a cycle flag is set: Tab sends `gestureNext` (the guest takes the line it already has from `engagementInput`), the field empties and keeps the focus. Shift+Tab sends `gesturePrevious` while a gesture runs and a value was stepped past, else leaves. Enter submits, Escape aborts.
- A press on a drawing surface does not take the focus from the entry line.
- Space: tap (on release, unless the pointer was used) fires the bound gesture action; hold and drag pans.
- Both hosts' surfaces are focusable (`data-drawing-surface`) and a press focuses them. The 2D surface is now a named group ("Drawing" / "Zeichnung").

## Pointer and camera

- While a tool is armed: middle drag or Alt+drag orbits, right drag or Shift+middle pans (shown in the tool hint).
- Pointer moves: one in flight plus the newest; the final position is flushed before press and release. Every canvas.
- 2D canvas, every canvas: middle or Space+drag and two-finger scroll pan, pinch or Ctrl+wheel zooms at the pointer, Shift+1 fits all, Shift+2 fits the selection, local hover highlight where idle moves are off (circle and line hit layers).
- Tooltips: utility toggles read "Wall (W)" from `UtilityDefinition.keys`.
- Context menu: the 2D canvas now sends the hit layer id and `meta.selectionIds` to the plugin's `contextMenu` and appends Zoom to fit / Zoom to selection (EN, DE). The 3D host already sent both.

## 3D zoom

Shift+1 frames everything, Shift+2 the selection, with the pointer over the 3D view or the focus inside (`R/🌐️World3dHost/🔍️view-fit`). Bounds come from the drawn group, or from mesh vertices for the selection; the camera flies for 200 ms, at once under reduced motion, and the pose is published like a user move.

## Failures that are not from this work

- `🏛️ShellHost/🏗️dock-assembly/🧪️tests/🔗️refs.test.ts`: the working tree differs from HEAD in `dock-assembly/🟦️.ts` and `🪟️panel-reveal-and-tool-tabs` (file time 21 Dec 19:14): the window ownership refs and the agent `ui_reveal`/`ui_focus` handling (`applyAgentShellCommandRef`) are gone. Someone's uncommitted removal; needs its author.
- `🛠️ShellHelpers/⏪️time-travel/🧪️tests/📡️reprojection-status`: committed code. `📥️document-load-effects` has `ownedLoad?.finish(false);` (committed 2 Dec) between `finally {` and `showLoad(null);`, which the source-text regex does not allow. The behaviour is right; the law is stale.

## Tests

- Vitest World3dHost, Canvas2dHost, ShellHost, UtilityTree: 402 of 403 (the one failure is `refs.test.ts`, above). Includes `🎯️drawing-surface` and `⌨️entry-line`.
- ShellHelpers run also fails `empty-dock-notice` (Playwright browser not installed).
- `🖌️Paint2dHost/🟦️.tsx` imports `./🖼️images/🟦️.ts`, which does not exist, so every suite that loads it fails to import (blocker g1-m15-337, another worker's). The runs above stubbed that one import.
- Bun: gesture-keys 32, view-fit 5, idle-hover 5, navigation 10, shortcut-tooltip 1, working-plane 12 pass.
- `📐️Canvas2dHost/👆️pointer-lane` bun test "a stalled guest receives every captured sample in order" contradicts the registered newest-256 law (`gesture-sample-lane`); I kept the law.
- Unregistered tests failing for features that were never committed: `🌐️World3dHost/🧪️tests/🧩️component/{authored-edge,authored-edge-marquee,authored-face,authored-vertex-marquee,marquee-activation}.test.ts`, `hover-publication-order.test.ts`, `📐️Canvas2dHost/🧪️tests/🎞️camera-paint-count/image-custody.test.ts`.

## Unverified and open

- No typecheck, no Rust compile, no browser.
- wgpu host (later batch, Rust): gesture key routing including `gestureCycle`/`engagementCycle` and Shift+Tab, idle-move suppression, local hover, pan/zoom/fit, canvas context menu hits and view rows.
- A scene sets `gestureCycle`/`engagementCycle` during gestures too; `gesture` alone no longer routes Tab.

## Agent shell tests, reprojection status, trackpad and touch (22 Dec)

### Tests

- `dock-assembly/🧪️tests/🔗️refs.test.ts`: the artifact route gets the window ownership refs, the panel paths get none.
- New `🪞️agent-shell-state/🧪️tests/🪝️port.test.ts` (registered): `focusWindow`, `setPanelPath`, `openDialog` through the port. None of the old refusals disappeared. Window not found and panel path not found are now `shell.unknown-target`; an undeclared dialog is `dialog.unknown:<id>`.
- `📡️reprojection-status`: the source-text law is replaced by a run of `applyLoadDocumentEffect` (settles, fails, is cancelled).

### Touch

| Gesture | 2D | 3D |
| --- | --- | --- |
| One finger with a tool armed | draws; the press is sent once the finger travels 8 px or lifts | draws; the press is sent after 4 px or on lift; the camera no longer turns with it |
| Two fingers | pinch zoom and pan; an unsent press is dropped, a running one cancelled | pinch zoom and pan; an unsent press is dropped and no longer leaves a stuck press |
| Held finger (500 ms) | context menu, nothing drawn | context menu, nothing drawn; on a suggestion target it opens the suggestions as before |

Mechanism: `attachTouchContextMenuV1` (`👆️long-press`) raises the same `contextmenu` event a mouse does and swallows a second native one. `WasmCanvas` (all 2D canvases, also paint) and the 3D engagement hold a touch press. `useWorldOrbitRightMouseBindings` takes one-finger orbit away from a claimed press.

Tests: `📐️Canvas2dHost/🧪️tests/👆️touch` (7 rows, fixture), `🌐️World3dHost/🧪️tests/👆️touch-orbit`, three touch rows in `engagement-gesture.json`. World3dHost, Canvas2dHost, ShellHost, UtilityTree and reprojection-status: 39 files, 425 tests pass; long-press and left-press-orbit (bun): 12 pass.

### Trackpad

- 2D: two-finger scroll pans, pinch (ctrl+wheel) zooms at the pointer.
- 3D: two-finger scroll and ctrl+wheel pinch zoom; Alt+drag orbits; two-finger click drag pans.

## Gesture bar and two-finger orbit (22 Dec)

### Gesture bar (`🎛️gesture-bar`)

- Shown when the scene publishes a running gesture or a Tab target (`engagementGesture`/`engagementCycle`, meta `gesture`/`gestureCycle`) and the last pointer was a finger. No new scene field.
- Keys: the app's own `canvasEscape`, `gestureBack`, `gestureNext`, `gestureMirror` and whatever Enter is bound to, with the app's action labels; only those the window declares. With a Tab target alone, Back and Done are left out.
- "Add to selection" (`ui.host.gestureAdd`, EN/DE) replaces Shift for touch in that window while the bar is shown.
- Selection state: after touch input under the select tool, with something selected and no gesture, the bar holds only "Add to selection" and "Clear selection" (`ui.host.gestureClear`, the framework's `clearSelection`; a 3D scene without an interaction domain gets an empty `worldPick`). The next mouse or pen input hides it.
- 44 px targets, `role="toolbar"`, `aria-pressed` on the toggle, glass chip row as the window chrome uses. It sits on the half of the surface the finger is not on; pressing it does not move it.
- The shell registers the command source (`registerGestureCommandSourceV1`); a run goes the same way as the key.

### Fingers in 3D while the one-finger press is claimed (armed tool, selection drag)

One finger draws, two fingers orbit by their drag and zoom by their spread, three fingers pan. Without a claim two fingers pan and zoom and one orbits, as before. A projection that forbids rotation pans with two. `applyWorldOrbitClaimedTouch` in the orbit rig; checked against three's `OrbitControls`. This also restores the camera commit after a two-finger gesture with a tool armed. 2D is unchanged.

### Tests

`🎛️gesture-bar/🧪️tests/🎛️bar`, `📐️Canvas2dHost/🧪️tests/🎛️gesture-bar`, `🌐️World3dHost/🧪️tests/🎛️gesture-bar` and `✌️two-finger-orbit`. World3dHost, Canvas2dHost, ShellHost, UtilityTree, gesture-bar and reprojection-status: 43 files, 437 tests pass.

The runs stubbed (in the scratchpad config only, nothing in the tree) files still queued for sync to this machine, such as `✂️surface-intersections` and `🗺️fill-regions`.

### Open

- "Add to selection" shows once something is selected; the first element is picked by a plain tap.
- Turn, raise, lower and system keys (`gestureTurn`, `gestureRaise`, `gestureSystem`) have no button; the typed entry line needs the virtual keyboard.
- `gesturePrevious` has no button.
- A second finger during a travelled stroke sends `cancelled: true`; whether a click chain survives that is the guest's rule (not checked).
- 2D handle overlays (gumball) and the 3D volume brush still act on touch-down.
- Safari/WKWebView trackpad pinch may raise `gesture*` events instead of ctrl+wheel; not verified.
- iOS text callout on a held finger is not suppressed by CSS; not verified.
- wgpu host: no gesture bar, touch hold, long press or two-finger orbit; later Rust batch.
- Not verified on any touch or trackpad device; no typecheck.

`🖼️canvas/🎨️react-renderer/🧪️tests/pointer-identity.test.tsx` expects a `pointerId` that `WasmCanvas` does not pass, also at HEAD.

## `WasmCanvas` pointer identity (22 Dec)

`WasmCanvas` now passes `pointerId` as the last argument of `pointerDown`, `pointerMove`, `pointerUp` and `pointerCancel`, and ignores moves, releases and cancels of a second pointer while one is pressed (a hovering mouse or pen could end a finger's stroke before). Sessions never see both contacts of a pinch, so the id serves sessions that keep state per contact. `pointer-identity.test.tsx` was not registered in the canvas renderer's vitest config; it is now, and passes. Canvas renderer 11 of 11.

## Rerun without stubs (22 Dec 07:16)

`repo replica status`: 762 incoming files still queued (802 at 07:03).

- Canvas renderer, real config: 2 files, 11 of 11 pass.
- World3dHost, Canvas2dHost, ShellHost, UtilityTree, gesture-bar, reprojection-status, real config: 42 of 43 files, 418 of 418 tests pass.
- Not loaded: `🌐️World3dHost/🧪️tests/🧩️component` (25 tests; they passed with stubs), because `🕸️NodeGraph/♿️outline/🟦️.tsx` has not arrived.
- Also still missing under the same trees: `🕸️NodeGraph/{⌨️flow-keys,⌨️keymap,🎥️camera,🧲️placement}`, `ShellHost/⚡️host-effects/🗿️artifact-request-effect`, `🔌️plugin/🗿️artifact-access`.

Rerun that one suite once the queue is empty.

## Editing a text in place (request by gestures, 22 Dec)

A canvas meta record `textEdit: {x, y, text, multiline, name}` opens a field at that spot (`📐️Canvas2dHost/🔤️text-edit/🟦️.tsx`): focused, text selected, `name` as accessible name. Typing sends `engagementInput`, Enter `engagementSubmit`, Escape `canvasEscape`, each with the window id; Shift+Enter breaks the line when `multiline`. The field goes with the record and returns focus to the drawing. It follows pan and zoom when the host re-renders, not between renders.

Deviation: it is not the window's own entry `Input` moved to the spot. That one is single-line, holds its own draft and cannot be given a text by the host, so this is a second view of the same entry line (same actions, same guest state), and the window's field stays where it is.

Also: two touch taps within 350 ms and 24 px are a double click in the canvas renderer (the browser's own `dblclick` after touch is ignored); `canvasGestureFlagsV1` now reads all meta records, so the extra record does not hide `gesture`; taps in the field are not taken by the touch context menu or the surface focus.

Tests (vitest, real config, all pass): Canvas2dHost 15 files / 180 tests (before the last pointer-down line in the field; text-edit 3/3 rerun after it), ShellHost 2 / 8, gesture-bar 3 / 16, World3dHost touch and two-finger 3 / 16, canvas renderer 2 / 11. New: `📐️Canvas2dHost/🧪️tests/🔤️text-edit`, a double-tap row in `🧫️fixtures/👆️touch.json`. No framework Rust needed; the wgpu host has no in-place field. Unverified: typecheck, browser, the guest patch.

## The in-place field follows the camera (coordinator request, 22 Dec)

This replaces "It follows pan and zoom when the host re-renders" above.

- The canvas camera ref now tells subscribers on every write (`observedCameraRefV1`, `📷️camera-math`). The field sets its own `transform` from that, without a React render; position is the anchor, scale is the zoom relative to the zoom it opened at, clamped to 12..28 px text.
- It is held inside the drawing. Once it would miss the drawing entirely it turns transparent and takes no pointer input (it stays focused, so selection and IME composition survive); it returns with the text. Scrolling never submits or cancels.
- Wheel and non-primary buttons over it are passed to the canvas; a middle or right press on the drawing does not take the focus away.

Tests: `🧫️fixtures/🔤️text-edit.json` (pan, zoom, both scale limits, edges, out and back; positions checked against a three.js `OrthographicCamera`), plus focus, selection, `compositionstart`, under 16 ms per camera write, wheel, middle button and focus keeping. jsdom cannot show a real IME, pointer capture or frame timing: all three are unverified until the browser build.

Host and shell files, one after another (`--no-file-parallelism`, real config): 45 files / 458 tests pass. Canvas renderer not rerun (unchanged since 2 / 11).

Type check (`repo typecheck --no-importers`, three calls over the TS files I changed today; importers not checked; six generated outputs could not be refreshed): found and fixed 11 errors, last call 0. They were: `as="button"` on `SharedBorderRowCell` (gesture bar), the three-way member of `GestureKeyDecisionV1` not narrowing, a missing `args` on the fallback descriptor, plain strings as `ContextMenuItem.label` in the canvas fit rows, a two-argument `render` in the new test, and `contextTarget(...).pick`.

Open: the canvas context menu calls `contextPickV1(target.pick, ...)` (select the pointed item before the menu opens). Not my edit, and `contextTarget` never supplies `pick`, so it does nothing on the 2D canvas. I only declared the optional field so it type-checks; its author still has to say where `{domainId, granularity}` comes from.

## Context menu selects what it points at (coordinator request, 22 Dec)

This replaces the "Open" note about `contextPickV1` above. That code was the host half of the intent (select the pointed item first) without a source for `pick`.

Behaviour (pointer: right button, long press, ctrl click): an unselected element is selected (with its group), a selected one and empty space leave the selection, then the menu opens. Shift+F10 and the menu key pick nothing and open the selection's menu. A running gesture is never re-selected.

- 2D canvas, TypeScript, meta layer: `contextPick: true` makes the host send `canvasPointerDown {context: true}` before the menu (the guest has the hit test, groups and entered group); `pick: {domainId, granularity}` lets the host send `interactionSelect` itself where layer ids are targets. Either one means a secondary press is no canvas input. `secondaryGesture: true` with `gesture` hands the right button to the gesture and opens no menu. Without any of these nothing changes.
- 3D: `world3dContextPickV1` raycasts the instance at the menu's point (no hover needed, so long press works) and sends `interactionSelect` with the instance's granularity.
- BIM: `context-pick-1222.patch` (applies, not compiled): the meta record declares `contextPick`, `canvasPointerDown` takes `context`, `run_context` and `select::context_pick` select without reaching any tool; four cases in the group table. Until it is applied, a right press on a BIM plan is still a normal press: it can clear the selection or place a point with a tool armed.

Limits: in section and sheet windows the select tool does not pick elements at all (no storey linework there), so a context menu selects nothing there, the same as a left click. Meta record fixtures or Rust tests that compare the plan's meta layer exactly will need `contextPick` once the patch is in. 3D grouping relies on the guest's expansion of `interactionSelect`.

Tests: `📐️Canvas2dHost/🧪️tests/🖱️context-pick` (9 rows in `🧫️fixtures/🖱️context-pick.json`), `🌐️World3dHost/🧪️tests/🖱️context-pick` (7).

Browser check for the harness agent: see the message to a8e41d6c5e9dc654e.

Keyboard route fixed while doing this: the 2D canvas never wired its Shift+F10 and menu-key handler (nor passed `dispatch` to the menu), and the 3D host sent both keys to marker suggestions only, so no context menu opened. Now 2D is wired, and 3D opens the context menu unless a marker is focused. Test: `🌐️World3dHost/🧪️tests/⌨️menu-key` (2).

Results (22 Dec, 10:57): host and shell files one after another, 49 files / 488 tests, 487 pass. The one failure is `📐️Canvas2dHost/🧪️tests/🖱️input-contract` "pans on a left drag and a right drag only when...": `setCamera` now comes before `canvasPointerDown`, part of the camera commit change the refresh-scope agent is making. `repo typecheck --no-importers` on the 9 files of this change: 0 errors (importers not checked, 5 generated outputs not refreshed because `blob-folder`'s Rust crate was missing on this Mac). Nothing tried in a browser, patch not compiled.

## Restoring what the overwrite removed (22 Dec, 14:45-15:00)

Method: each `.cache/f/lost` version compared with the journal revision it was built on, then every renderer file this Mac published today compared with the live tree, in both directions.

Back: `gestureTakesSecondary`/`contextPick` (layers-session); the camera commit scheduler in the 2D scene; the 3D context pick, Shift+F10/menu key and `mergedComponentTargets` in `World3dHost`; in `Canvas2dHost` the peer (g1-m10) work our write had removed (text overlay mount, outline, editable-target guard); the peer's `!selection.toolPick` in `instance-layers`; three vitest registrations.

`textEdit` now belongs to the peer's text overlay only. BIM's record is `textEntry` (TypeScript done; `text-edit-key-1222.patch` for the guest, applies, not compiled).

Tests 14:58, host and shell files one at a time: all pass except `👆️pointer-type` pen and touch (the pointer-lane revision that carries `pointerType`, g1-m10 14:35, is not on this Mac yet) and `🖱️input-contract` "right-button-gesture" (g1-m22 made a secondary press canvas input only under meta `secondaryPresses`; the shared camera-gesture fixture still expects it without). No type check, nothing in a browser.

Open: `instance-layers` has a newer peer revision (g1-m20 14:24) not yet applied here, and it lacks the `toolPick` line. ShellHost losses seen for another owner: `📎️local-folders` and `🗄️shell-uri-documents/close-document` (g1-m17 autosave decision), `📤️document-transfer-tabs/scope` (g1-m18).

"right-button-gesture" decided: the opt-in stands (the wgpu host follows it too). The shared camera-gesture fixture row now declares `secondaryPresses`, the React contract test puts it on the meta layer, and the session reads it from the layers at the press instead of from the last painted frame. The wgpu test needs `secondary-presses-1222.patch` (applies, not compiled). `Canvas2dHost` files: 263 of 265 pass; the two left are the pointer-type rows waiting for the newer pointer-lane.

15:22: took g1-m10's `👆️pointer-lane`, `⌨️window-scope` (+ fixture), `apply-named-layout` and `surface-views`; the g1-m20 heads of `World3dHost` and `instance-layers` were already in the live files, which are head plus our lines. One at a time, low memory: Canvas2dHost 28 files / 265 tests, World3dHost 15 / 141, ShellHost 13 / 118, all pass. The first Canvas2dHost start was killed (exit 143) before any test ran; the rerun passed in 31 s.

## 17:25 Media route module missing

Missing: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts`. No origin had published it (journals read up to 17:20). Stand-in, not in the live tree: `media-route-1222/route.ts`. It is written from its uses, so the real module may behave differently; `maximumCount` is typed but never set, because no published file says how a command declares it.

Other files of the sets (placement, clipboard-activation, surface-point, downloads, file-drop-port) were waiting heads at 17:04 and were live at 17:20 (not taken by me).

Runs with the stand-in put in place by a vite resolve hook (scratch config, live tree untouched):
- media-clipboard, file-drop, picked-file, natural-file (drop and export), clipboard, window-action-panel, save-unavailable: 161 of 162.
- command-funnel with `--environment node`: 21 of 21 (under jsdom its `new URL(..., import.meta.url)` fails to load).
- Canvas2dHost 265 of 265, ShellHost 118 of 118, open-with 6, natural-scope 44, package-routing 50.
- Placement steps (`planDroppedFilesV1`, `droppedSizeV1`) have no test of their own.

Breaks:
- `🧪️tests/💾️media-export-and-natural-files/🟦️.ts` line 454 expects `data:application/octet-stream`; the newer downloads module labels the file with its own type. Peer test not updated.
- `📋️clipboard-activation/🧪️tests/shortcut-owner` imports `appOwnsWorkspaceClipboardShortcutV1`, which no version at hand exports (older test, not from these sets).

Our changes: no break found. Canvas2dHost surface carries `data-drawing-surface` and the window id the new paste point reads. BIM declares no media or drop port, so an `.ifc` drop still goes to open-with. Read from code, not tried: an image pasted from the context menu lands where the menu item was clicked, not at the right-click point.

## 18:25 Starting the BIM playground while two modules are missing

Two modules are imported by the shell and were never published (journals read at 18:20):
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts`
- `🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts` (new: the pixel editing module imports it since 17:48; static chain Paint2dHost -> renderer -> shell entry)

No imported name is missing otherwise (esbuild over the dev entry and its two workers, 1765 modules, 0 errors with both stand-ins).

Why a hook in the dependency cache: every file the replica does not ignore is shared, the dev command picks a checked-in Vite config, Bun loads no preload from a user config here, and the tool environment drops `BUN_OPTIONS` and `NODE_OPTIONS`. `local-hook.py` appends a few lines to the installed `@vitejs/plugin-react` under `.cache` (never replicated). They do nothing unless `SEMIO_VITE_STAND_IN` is set. The stand-in gives way by itself: it is served only while the live file is absent.

Steps, from the repository root, with `T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/media-route-1222"`:
1. `node "$T/walk.mjs"` . `STAND-IN` lines name what is still missing; no `STAND-IN` line means skip to a plain start. Any `ERROR` or `MISSING FILE` line is something new.
2. `python3 -I "$T/local-hook.py" on`
3. `SEMIO_VITE_STAND_IN="$PWD/$T/stand-in-plugin.mjs" SEMIO_LANGUAGE=en SEMIO_VITE_HMR=0 repo ./📜️script.ts dev playground bim react prototype`
4. The server log must show `[stand-in] serving ...` once per missing module. If it does not, run `local-hook.py status`: a dependency sync replaces the cache and drops the hook.
5. After the test: `python3 -I "$T/local-hook.py" off`. If a real module arrives while the server runs, restart it.

Verified with `verify.mjs` under the pinned Bun and Vite 7.3.7, hook on: both imports resolve to the stand-ins, the transformed importer points at them, and in a scratch tree the dependency scan uses the stand-in without the real file and the real file with it. With the variable unset the imports fail as before. The playground itself was not started, so the env variable reaching the Vite process through `repo` is expected, not observed. The hook is off now.

Limits: the route stand-in is written from its uses; the pressure stand-in is the earlier round brush and ignores pen pressure. Not covered by the walk: the generated session module and generated wasm packages, which the run itself produces.
