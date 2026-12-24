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

## 20:25 Shell check after the originals arrived

- Own changes: nothing lost in the guarded files. State saved with `guard.sh save`.
- Suites: Canvas2dHost 269/269, World3dHost 144/144, file-action 7/7, media-clipboard 9/9, store worker 23/23, natural-source 32/33 then 15/15 on rerun of the 200 MB memory test, ShellHost 114/118.
- ShellHost failures: four in `🪞️agent-shell-state/🧪️tests/🪝️port.test.ts`. Its mock has no `controlKeybindings`; the test is older than the port.
- Shell does not load without the hook. `agentDispatchAnswerV1` (`🚧️agent-replacement-guard`) and `windowUiBodiesV1` (`🧱️built-node-stores`) are imported by g1-m14's files and published nowhere in that form.
- Also half arrived, no load failure: `AgentBridge` still calls `execute` synchronously and passes no notice, so an agent's `setActiveExample` is answered as failed. `window-heads.test.ts` expects a `surface` argument of `storeFor` that the live store cache does not have.

Fallback for the browser test (hook is off now). From the repository root:

```
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/media-route-1222"
node "$T/walk.mjs"
python3 -I "$T/local-hook.py" on
SEMIO_VITE_STAND_IN="$PWD/$T/stand-in-plugin.mjs" SEMIO_LANGUAGE=en SEMIO_VITE_HMR=0 repo ./📜️script.ts dev playground bim react prototype
python3 -I "$T/local-hook.py" off
```

`walk.mjs` with `modules N errors 0` means the originals are there: then start without the hook and without `SEMIO_VITE_STAND_IN`. `walk.mjs --hook` shows the result with the additions. The additions are in `missing-exports.mjs` and are served only while the live file does not export the name.

## 23 Dec 02:45 Snapshot playground `/Users/ueli/.l/3f08/c/bbbb463d030d`

**Will break at first load without a remedy.** The snapshot's `node_modules` is the live dependency cache, whose `@semio-tech/*` links point into the live tree. Vite follows them: `walk.mjs` on the snapshot reads 1571 of 2303 modules live, some twice (snapshot copy and live copy). The live `🌉️agent-artifact-route` imports `📖️guest-calls`, which is absent and unpublished.

**Remedy, before Vite loads its config** (restart the server if it already serves):

```
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/media-route-1222"
python3 -I "$T/local-hook.py" on /Users/ueli/.l/3f08/c/bbbb463d030d
python3 -I "$T/local-hook.py" off      # after the test
```

No environment variable needed. The log then shows `[snapshot-pin] reading ...`. A dependency sync drops the hook: check `local-hook.py status`. With the pin (`walk.mjs --pin` and `SEMIO_WALK_ROOT`): 1764 modules, 0 live, 0 missing files or names. Vite check: `verify-pin.mjs`. Only importers inside the given snapshot are remapped.

**Engine packages** (surface, flow, editor, node graph): only `🪝️host-ports/🕸️wasm-bindings` imports them, all with `import()`. The shell loads without them: Vite's `semio-managed-wasm-packages` plugin resolves surface, editor and graph without checking the files, the flow stub plugin serves flow from source. BIM's Canvas2d, World3d, tables and drawings ask for none. A text editor or node graph surface would fail when opened. Remedy, no build (packages built 22 Dec 02:23-02:32, staleness not checked), once the cut's products exist:

```
P=.cache/b/p/m; C=$P/c/bbbb463d030dd06660bd16da9375f21cf529be9e48dbb9dc5fc4bee22fa964d6/browser/prototype/wasm-packages
mkdir -p "$C" && cp -Rn $P/browser/prototype/wasm-packages/{0eac234ec2c308c96333b196,901f7777ac37d0b41cc143fe,c31d3002bfa916304f57c297} "$C/"
```

A fresh build is `repo run @semio-tech/framework-{surface,editor,os-node-graph}-rs:wasm` (a cargo wasm build, not run).

**Snapshot TypeScript**: own fixes are in; `PluginRuntime/📚️natural-source` (with its import receipts) equals the verified state. Eight guarded files are older than the 18:56 and 20:10 peer changes, consistently with each other. Store and plugin child workers resolve. Session module and fonts are staged by the serve itself and could not be checked yet.

## 23 Dec 03:10 Plan B playground, serving on http://127.0.0.1:6320/

Start: `sh T/planb-serve.sh` (`--module` transpiles the component again). Stop: kill the `bun` listening on 6320. Log: `~/.frz/planb/serve.log`.

- Root `~/.frz/planb/src` is an APFS copy of snapshot `bbbb463d030d`, so nothing is written into the snapshot or the live tree. `planb/serve.mjs` runs the snapshot's own BIM Vite config with `pin-snapshot.mjs`.
- `planb/module.mjs` transpiles `~/.frz/bim-component-1223b` with the existing `semio-native-transpile` and the snapshot's own functions (transpile, preview2 rewrite, host shim, bridge); the descriptor pair is the live one.
- Reused from the build of 22 Dec 02:18: session module, activation receipt, shard worker, preview2 shim, engine packages, fonts.
- Not the official publication: `🧾️receipt.json` carries the new wasm digest, but its source digest and source list are old, its descriptor digest is that of the `.semio` file, and there is no `🧾️transpile.json` or descriptor probe.
- Checked by fetching: 2315 modules from the entry with no failed request, bridge, component JS and its three cores, shim imports, shard worker, fonts. Nothing was executed in a browser.

## 23 Dec 03:55 Shell findings from the plan B playground

Reproduced and retested headless on :6320 with `host-findings/probe.ts <step> <dir>` (steps in `host-findings/steps.ts`, restart with `host-findings/restart.sh`). Fixes are live and in `~/.frz/planb/src`.

| # | Cause | Fix | Browser retest |
|---|---|---|---|
| 1a | `rowText` read only string labels; action rows are `<span title>` elements | `nodeText` walks element children (`Tree/🔎️search`) | yes, "create" keeps "Create View…" |
| 1b | hit count was screen-reader only | "No matches" is visible | yes |
| 1c | `t()` returns `unknown`, so the compiler already rejects an object label; it had not been run. No other object-label use found | none | - |
| 1d | no rendered test | `Tree/🧪️tests/🎛️search-box` | - |
| 1e | window bodies had a boundary, pane bodies and panel trees had none | `WindowPane/🧯️fault-boundary` (Retry, EN/DE); shell boundary always offers Retry | no (unit test only) |
| 2 | error tone put danger-deep text on danger; warning was a 10 % wash; notice sat over navbar; 4 s for errors | ground colours plus 2 px tone border, above the footer chips, warnings and errors 10 s | yes (light and dark, about 17:1) |
| 3 | command ingress fault was thrown as a plain `Error`; the example opener then replaced the notice with "could not be delivered" | `commandIngressFaultError` keeps the guest's fault; the opener tells the guest's words | yes |
| 4 | the shell reads group labels from the app labels overlay, but no plugin SDK code produces that overlay | not changed, see below | reproduced by ids only |
| 5 | panel tab frame was `shrink-0` without `max-w-full`, so tabs stuck out of the panel | `panelAnchorTabBarClass` has `max-w-full`; tabs scroll inside the panel | yes |
| 6 | the first Escape folded the utility pane the tool had opened | `registerEscapeKeeperV1`: a canvas with a running gesture or an armed tool keeps Escape | yes (1st cancels the wall, 2nd leaves the tool) |

Open:
- 4: proposal is `UtilityDefinition.groupLabel: Option<LocalizedLabel>` (Rust manifest, generated TS, shell reads it), BIM fills it. Not done.
- BIM: example "house" is refused with `missing required field 'groups' at 2513:1`.
- wgpu notice keeps the old tones and the single 4 s duration (Rust, later batch).
- Tests failing outside this change: `PluginRuntime/📬️typed-result/fault-notices.test.ts` 4 settlement cases (21 pass; live file differs from the snapshot), `Panel/🧪️tests/🧩️component/header-clipping.tsx` 3 cases expecting `overflow-clip` on a chrome-hosted stack.

Suites after the changes: Canvas2dHost 275/275, World3dHost 144/144, ShellHost 53 passed (1 file cannot load: `ShellHost/🪞️agent-shell-state/🧪️tests` misses a fixture, not touched here), Panel component 4/4, Window 26/26, command funnel 21/21, fault settle, guest refusal, deadline and window panes 34/34, gesture keys 33/33, escape arbiter 12/12, notice 4/4, tree search, rename, Tree component and pane fault boundary pass. Renderer files changed here were not type-checked.

## 23 Dec: data folder, group labels, action grouping, empty-state starts

(1) Plan B keeps documents in `~/.frz/planb/data` (`T/planb/serve.mjs` sets `S_DATA_DIR`). IFC opens and Save File downloads it. BCF goes through File > Import Issues. BIM imports no DXF. `.dsl.semio` is claimed by stdio's `.semio` format, so it never reaches the BIM editor.

(2) Patch, not applied: `T/host-input-group-label-1223.patch` (and `…-snapshot-66865e6e7f55.patch`, same hunks at other line numbers). `UtilityDefinition.groupLabel` through manifest Rust, JSON schema, projection rows, generated TS, React and wgpu shell; BIM labels for ten groups (the tenth is `sheet`). `git apply --check` passes on both trees. The shell half was run once in the plan B copy (en "Shapes", de "Formen") and reverted. Rust not compiled; new vitest and Rust tests not run.

(3) The shell already groups by `ActionDefinition.category` (rail sections and menu bar menus). BIM sends none on window actions, only on artifact commands (`document`, `transfer`). For BIM (editor manifest): set `category` per action with taxonomy ids, which have EN and DE labels in the shell: `tools` (arm a tool), `create`, `transform` (modify), `view`, `selection`, `transfer`/`export`. Own names such as Draw or Annotate would need a manifest category label. Also every rail row is disabled because the armed `select` utility has `allows_actions_while_active: false`; BIM should set it true for `select`. The menu bar list scrolls.

(4) Proposal: `WindowKindDefinition.emptyStateActions: string[]` (action ids, plus the shell's own `openFile` and `loadExample`) and `empty: true` on the surface scene. The shell draws the scene's message with one real button per action over the surface; labels from the action definitions, shell starts from shell terms; hidden once `empty` is false.

## 23 Dec: import refusal reasons, Open File naming, "input could not be delivered"

Live and in `~/.frz/planb/src`: a media port refusal worded as one code becomes that fault code (`typed-result`), the natural file route tells the app's declared notice, and Open File names the app entry whose file declaration accepts the extension (no plugin names in the framework). Checked with `issues.bcf`: "“issues.bcf” was not imported. The BCF file names no element of this model. Is it from another model?" and, via Open File, "… choose “Import Issues”." Tests: file actions 12/12, picked file 65/65, document load 7/7, fault notices 4/4; one failure in `💾️media-export-and-natural-files` (media type of a download), not from these files.

The refusal notice came from a right-click on the plan, not from Escape (Escape alone is clean). Guest panic `Menu::action: unknown action id "pasteInPlace"`: `✏️editor/🖥️play-app/🦀️.rs` `window_menu` adds `duplicateSelection`, `pasteInPlace`, `deleteSelection` as actions, but they are declared as commands. Fix (BIM): `.command("duplicateSelection")`, `.command("pasteInPlace")`, `.destructive_command("deleteSelection")` in both branches.

## 23 Dec: empty state of a surface (live in the shell) and the combined patch

Contract (`🧱️elements/🈳️empty-state/🧬️schema/🔣️.json`): `{message, actions: [{action, label, args?}]}`, every text already localized by the guest. A canvas 2d scene carries it as `emptyState` on a `meta` layer record, a world 3d scene as `emptyState` in its selection JSON. `loadExample` is performed by the shell with the app's registered examples (several: the button unfolds them; none: no button); every other action goes through the window's ordinary dispatch, `openArtifactFile` included. This replaces the earlier `WindowKindDefinition.emptyStateActions` proposal: it needs no framework Rust (and would have meant editing 173 struct literals in 160 files).

Shell (live, not yet in the plan B copy): overlay centred, wrapping, `role=status` message, group named by it, 44 px buttons, Enter/Space and presses stay off the surface. wgpu draws none of it.

Patch `host-input-group-label-empty-state-1223.patch` (and `-snapshot-66865e6e7f55`), not applied: groupLabel (framework Rust, schema, bindings, shell, BIM groups) and BIM `empty_record` for plan (three starts on a model without storeys), section and sheet (message), labels EN/DE, tests. The canvas hint text goes away. The world 3D window states none: its pages are cached without the locale. The snapshot variant's `createEntity` has no starter, so the ground-floor button needs the current BIM there. Generator: scratchpad `gl/make.py`.

Rebased 23 Dec: the snapshot variant now applies to base 66865e6e7f55 overlaid with the live versions of the files in `snapshot-fixes.txt` (the earlier remark about the starter no longer holds there). The plan's empty state is built in `empty_plan` and closes the view-less layer. No cache key changed: it exists only while the plan has no view, `LayerKey` holds the view, the revision (hence "has storeys") and the locale, and `static_layer_over` reuses only layers with linework; sheet and section key on the active sheet or view likewise. Test `a_kept_empty_layer_gives_way_as_soon_as_the_model_has_a_plan_view`.

## 23 Dec: blur hostEvent only when a gesture can be open

`windowHostEventHandlersV1(..., gestureMayBeOpen)` forwards `blur` only when a pointer or key (not Tab) is held in the pane, a surface in it carries `data-gesture-open` (canvas `gesture`, world `engagementGesture`), the window or app has a tool other than `select*` armed, or the window's engagement is `sessionActive`. `captureLost` is unchanged. Limit: a plugin whose click-by-click gesture runs under `select*` without stating any of these is no longer told. Live and in `~/.frz/planb/src` (6320 restarted 06:27). Tests: `window-host-events` 8/8, `mode-windows` 4/4. Not yet measured in the browser (bim-browser asked).

### Other host events that cost a whole command (read from the dispatch sites, not measured)

| Event | How often | Effect in the guest | Action |
| --- | --- | --- | --- |
| `hostEvent` blur | every focus move out of a window | none unless a gesture is open | fixed |
| `noteShellCommand shell.windowActivate` | every re-activation of a window, also the same one after a deactivation | a history row | fixed: once per change of window |
| `noteShellCommand` panel toggle, panel tab, window split, close, move, resize (once when settled), dock move | per chrome action | a history row only | propose: attach the rows to the next command instead of sending each |
| `interactionHover`, `setHover`, `worldVortexHover` (3D) | once per change of the hovered element while the pointer moves, one in flight | hover highlight and presence | keep; the 2D canvas already highlights locally |
| `setCamera` | once per settled orbit, pan or zoom | stores the camera | keep; its answer should dirty nothing |
| `presenceHeartbeat` | interval, hub host mode only | presence | keep |
| pointer move on a canvas or world without a tool, drag or hover interest, key up, wheel itself, focus | none sent | | |

### View state of a command (measured by bim-browser, 719 B for a tool key)

`treeWindows` 221, `windowInstances` 185, `activeUtilityByWindowId` 180, then `activeWindowKindId`, `focusedWindowId`, `windowId`, `activeUtilityId`, `terminology`, `activeModeId`, `locale` (19 to 42 each). Proposal, schema unchanged for now: the addressed fields (`windowId`, `activeUtilityId`, `focusedWindowId`, `activeWindowKindId`, `activeModeId`) travel with each command; `windowInstances`, `activeUtilityByWindowId`, `treeWindows`, `locale`, `terminology` form a view base with a generation, sent only when it changes, the guest keeping the last one and asking again for one it does not hold. 460 B less was worth about 37 ms per command; a cheaper decoder gains the same without the risk.

## Chrome history rows in one command (patch `host-input-shell-notes-1223*.patch`, not applied)

- Before: panel toggle and tab, split, close, move, resize, dock move, activation and open-in-new-window each sent one `noteShellCommand`. N rows cost N commands.
- After: the shell holds the rows and sends one `noteShellCommand` for all of them (`followedBy` carries the further rows): before the next command that records history (not before `hostEvent` or `interactionHover`), 1 s after the last row, when the page is hidden, after 16 rows, and at once for a window close that retires a program. A real command after chrome work therefore costs one extra command, not N.
- Order: rows reach the guest before the command that follows them, so history order and undo stay as they were.
- Reload: the command log is session-only in the guest (`command_log`: "Never persisted"), so a reload clears it with or without this. Nothing is persisted in the shell.
- Save: the save is a command, so it flushes first.
- Not covered: rows still waiting when the app instance is replaced without a command are dropped (at most 1 s old).
- Needs the Rust half (reserved route records `followedBy`, item limit 64 -> 512 and its law fixture). Without it only the first row of a batch would be recorded, so the shell wiring is in the patch and not live. Live: the outbox module and its test (5/5).
- Not run: Rust tests, the patched wiring under vitest (the patched TypeScript only transpiles).

## 3D empty state (in `host-input-group-label-empty-state-1223*.patch`)

- The shell already draws it: BIM puts `"emptyState": {"message", "actions": [{"action","label","args"?}]}` into the world scene's `selection_json`.
- The patch does that for a model without storeys (`world::empty_world`, message `empty_model`, the same three starts as the plan, `kit::model_starts`). The value is part of `SceneKey`, so language changes and the first storey rebuild the scene.

## View state sent only when changed (proposal, not built)

- Today every command carries `windowInstances`, `activeUtilityByWindowId`, `treeWindows`, `locale` and `terminology`.
- Proposal: the addressed fields (`windowId`, `activeUtilityId`, `focusedWindowId`, `activeWindowKindId`, `activeModeId`) stay per command. The five others become a view base with a generation number; a command names the generation, the shell sends the base only when it changed, and the guest answers "not held" once so the shell resends it.
- Gain: at most the 37 ms per command that bim-browser measured for all of it (460 B less), below the visible spread. Cost: a protocol change in shell, schema, Rust guest and wgpu host, plus a resync path. Not worth building now.

## Click-by-click gestures under select*

- None in BIM. Every mode of `Select` (marquee, drag, wall handles, vertex, edge, column end, route, sliding opening, storey height from the section head line) starts on press and ends on release; `Arrange` on sheets likewise. A held pointer already opens the blur gate, and the windows state `running` from `tool.busy()`.
- Typing a distance for a selected opening and in-place text editing are not pointer gestures. Nothing for BIM to add.

## File > New (2026-12-23)

Built in the shell for every editor: `🏛️ShellHost/🆕️new-document` (contract, fixture, test) plus `newDocument` in the document-transfer scope.

- Entry: File / Datei, first item, "New" / "Neu", Alt+N, also in the command search; command id `os.newDocument`. Offered when the focused app is an editor with an artifact schema. One schema per app, so no kind chooser.
- Behaviour: fresh instance, switched to the app's "No example" document when the app registers examples, kept in the local catalogue, shown through the same publication as Open File. The replaced document is checkpointed and kept by the session switch. No boot example is loaded into the new one (`documentInitialized`).
- Vitest: new-document 7/7; os-command-shortcuts, registry-utilities, shell-option-locks, menu-bar, command-categories-and-dispatch, keybinding-route, natural-scope, ShellSearch pass. `acyclic-import-graph` fails with 38 cycles, none naming these files. No type check, no page check.
- Also copied into `~/.frz/planb/src`.

### BIM has to change for New to be empty

The starting content is `ArtifactEditor::reference_birth`, not a manifest default or a shell path: every new instance is born from it, and "No example" prints the same value (`editor-app` `catalogue_example_document("")`). BIM returns `default_snapshot()`, which parses the demo asset (`✏️editor/🖥️play-app/🦀️.rs` 402, `👁️viewer/🦀️.rs` 430). The shell cannot ask for anything emptier.

Fix: both return `ModelSnapshot::default()`; the test `the_editor_starts_from_the_demo_model` and the editor test fixture follow. The demo still loads on boot, because it is the first registered example.
Patch: `host-input-new-document-bim-empty-birth-1223.patch` (live), `...-1223-frz.patch` (`~/.frz/bim`); both apply in a dry run, not compiled, not applied. Not checked: other BIM tests that mount an app and expect demo content without loading it.

## After BIM's birth state became empty: who relied on the demo (2026-12-23, source reading)

- React boot: no. `resolveBootExampleId` picks `?example=` or the first offered example (demo) and the boot dispatches `setActiveExample` for it, whatever the birth state is.
- Native boot: no. `settle_boot` announces the resolved example. The other callers of `sync_session_chrome` only set the picker, so after a native app or role switch the picker could name Demo House over an empty document (not tried).
- "No example": now really empty (it showed the demo before).
- Scenario start: the driver opens `?example=house` and then picks "No example", which now is what it expects. The smoke script loads house, demo or office explicitly.
- Changed on purpose: BIM instances that never run the boot example (host mode: spaces, hub-created artifacts, headless creation) now start empty.
- Thumbnails and tutorials: BIM declares none.

## Shell notes, round 20 findings (for 1223e)

- Order: nothing awaits a note send; `outbox.before(action)` queues the rows and returns. Test sends down, move and up while the note is unanswered.
- Lost rows: rows are owned by the instance resolved when queued; if it is no longer in front they go straight to it. Program retirement (close, switch, reload) flushes and awaits before sealing.
- Size: batches are cut at 48 KiB and 448 values, an oversized row travels alone.
- Patch: `host-input-shell-notes-1223e.patch` (live), `...-1223e-frz.patch` (`~/.frz/bim`); replace the two `1223` shell-notes patches. Dry run clean, not type-checked or compiled. The outbox module is already live, vitest 9/9; the wiring is only in the patch.

## Document workflow (2026-12-23)

See `document-workflow-1223.md`. New module `ShellHost/🗂️local-documents`; `publishOpenedProgram` now clears the example picker; the page title moved from the context-menu register hook to `useDocumentTitleV1`. `planb` got the same edits except the empty-state button.

## Document limits and Save As (2026-12-23, 07:34)

Chords from text fields and change times are live (and in planb). `host-input-copy-boot-example-1223e(-frz).patch` reviewed by a4bbe854b4342dc14, his one finding (replace every occurrence in a member owner) fixed. bim-browser has the entry names and six test steps. `🧑‍💻dev/🧪️tests/📜️event-log-stream/event-log.test.ts` fails on its own import of a missing `💾️durability/appends.json` (not mine).

## Document size limits (patch 0d, live part)

- `0d` is applied in `~/.frz/bim`. The live shell now has the shell parts of 0b, 0c and 0d (12 files, listed in `typecheck-files-1223.txt`), with limits computed from the live constants.
- Rust, not applied: `host-input-kept-reopen-limit-live.patch` (native restore up to the archive maximum).
- Live tests have not run. The one attempt failed to import `ShellHelpers/labels/turn-refusal`, a file another worker had not written yet. Run `saved-state`, `natural-scope`, `open-with`, `local-documents`, `local-catalog`, `picked-file` after 1223c is copied.

## Live tests after the merge (09:20 to 09:25)

Pass: saved-state (except canvas.tsx), natural-scope 47, open-with 6, local-documents 9, catalog 5, picked-file 65, new-document 7, keybinding 10, shell-notes 9, UtilityTree 15, Tree rename, search box, search and field labels 12. Fail, not ours: `saved-state/canvas.tsx` 5/5 (fixture has no `spawnedWorkspacesRef`, which `canvas-footer` now reads).

## Start document, restore, page title, export notes (10:18 to 10:45)

- **Save of the start document failed** because the shell autosaves it under its own identity, and the local catalog refuses to write a document that has an open session. `keepProgramDocument` now closes that autosave before writing and reopens it when keeping fails.
- **Reload:** the open document, its folder and the current window are recorded per tab (`sessionStorage`), with `localStorage` as fallback. On load that document is attached before any other. The autosave and the restore wait until the boot example is loaded, so the example is never written over a stored document.
- **Page title:** the shell did own the page. The BIM app states no breadcrumb, so the title base was empty and nothing was written. The page's own title is now the fallback.
- **Export notes:** a program `notify` of several lines is shown as "<first line>: n notes" with a list that opens (EN, DE); such a notice stays until closed. BIM side: `1223e/7-host-input-export-notes-1223e-frz.patch`.
- **Open:** the mounted gbXML export returns a chunked download, which carries no effects, so its notes are still dropped. It needs a `report` field on `ArtifactDownloadOutput` that the publication turns into a `notify`. The energy export is not wired into `📤️export-model`. The note texts are English only.
- **Not checked:** no browser run and no type check. The reload path has no end-to-end test.
- **Unverified:** the new report-notice test in `🍞️transient-notice` failed once on a test call that does not exist in the UI test package. It is fixed but not rerun: since 10:37 the renderer test config does not load (`readProcessStartV1` declared twice).

## Later (10:45 to 10:55)

- The renderer config failed on a double import in `host-capacity/🎫️gate/📖️status/🟦️.ts` (not edited). With an in-memory dedupe hook: notice 5, host-effects 1, local-documents 13, natural-scope 47, picked-file 65, open-with 12, panel-hosting 7, new-document 8 pass.
- gbXML report: `1223e/8-host-input-download-report-1223e-frz.patch` and `host-input-download-report-live.patch`, sent to review. The original gbXML writer (`🌿️gbxml/🎟️*`) collects no notes, so nothing fills the field yet.
- Note texts: all of them with proposed codes, EN and DE and arguments are in `export-notes-catalog.json`. Sources not changed yet. Structural inference findings (`support/{id}: …`, `load/{id}: …`) also reach the IFC notes and are not in the catalog, since their texts come from the snapshot's `support_problem` and `load_problem`.
- Source change, to do: the exporters write `code` and arguments; the export command translates with the catalog; `ExportModel` gets the `locale` of the asking window like `📄️export-sheets` (the mounted export knows none); about 46 assertions in 17 test files follow.

## 11:10 Retry on an undrawable view, silent start-up drops, portioned type check

- Render-fault notice: "Try again"/"Erneut versuchen" button, handled by the shell (controller `framework.surface`): drops the window's or panel's cached hashes, held fault and patch rejections and refreshes, so the program mounts and renders the surface again. After two failures in a row also "Reload"/"Neu laden".
- A guest render error that failed the whole turn showed nothing (the refresh rejected and was only logged). Now the refused surfaces show the same notice (`SemioFaultError`, or `SurfaceRenderRefusedError` from turn-settle when a surface was never published).
- Not covered: retry inside a spawned window refreshes the primary session only. Not in plan B: its base has no render-fault notice.
- "A change the program requested was not applied ..." is now shown only when the dropped pass traces back to a person's or agent's input (input ledger, `droppedPassIsPersonsV1`); refresh and start-up passes log to the console. Ported to plan B. Which pass caused the first-start notice on 1223c was not observed in a browser.
- `typecheck-1223.sh`: portions of at most 8 files, `repo typecheck --local --no-importers --all-errors`, compiler heap 1800 MB, halves a portion that gives no result. Options `--list`, `--importers`, `--portion=`, `--heap=`. Tried with a stub only; the real compiler was not started.
- Plan B retry: `1223d-render-fault-retry-planb.patch`, applies after `1223d-render-fault-planb.patch` (not applied, not run).

## 13:03 Document and new instance

- Checked bim-browser's live fix (documentInitialized on adopt, autosave held until the reopen) against the Save of the start document and the per-tab memory, including reopened at page load then crash: they agree.
- Remaining: the reopen resolves before the folder is read, a failed load still counts as restarted, and a crash while Save holds the autosave released finds no document.
- Offered to the recovery owner: `ShellHost/🔗️document-rebind` (`rebindDocumentV1`), tests with a real folder 5/5, not wired.

## 13:20 Crash during the swap of a document's attachment

- While a save has the autosave attachment released, the released binding is noted with the complete archive (`ReleasedDocumentsV1`); a restart claims it (`documentsOfInstanceV1`), over anything the swap has opened so far. The note is dropped once the new binding is written and recorded.
- Covers Save, Save of import, open and File > New (all go through `keepProgramDocument`). Rename changes one catalog entry only; there is no Save As.
- Test `ShellHost/🔗️document-rebind/🧪️tests/swap.test.ts` + `🔀️swap.json`: 7/7 (real folders, real keep flow, program stood in). Guest recovery 11/11. Not tried in a browser.
- Type check, one portion (4 files, not these): 354 s, compiler peak seen about 240 MB, wrapper process 1.7 GB max resident, 0 errors in ours, 3 in others' files.
