# 🖼️ Canvas2d parity audit: native wgpu vs React/TypeScript

Read-only audit. No repo source edited, no builds, no cargo, no modifying git commands.

Path key used below:
- `R` = `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`
- `N` = `R/🎯️targets/🧊️wgpu` and `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu` (native Scenes)
- `TS` = `R/🧱️elements/📐️Canvas2dHost`
- `FW` = `/Users/ueli/Documents/semio/🧰️framework/🔨️modules` (framework modules, incl. touch-session and canvas-content)
- `RC` = `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx` (TS touch/double-tap source)

Legend: **exists** = native implements the behavior with the same numbers; **partly** = implemented with different numbers or missing a piece; **missing** = no native implementation found.

"Read" = I opened the lines. "Inferred" = I concluded from absence of a match or from a type/serde rule, without executing.

Search note: for "missing" claims, the searches are listed per item. All greps were scoped to `R`, `FW` or the named subtree. Whole-repo greps timed out, so I did not rely on them.

---

## Summary table

| # | Topic | Status | Key gap |
|---|---|---|---|
| 1 | Pointer identity, touch, held press, long press, double tap | partly | Touch slop, hold-until-travel, long press and touch double tap are not wired natively. The recogniser exists but has zero callers. Native mouse double-click is 400 ms / 4 px. |
| 2 | Middle/Space pan, two-finger pan, pinch/ctrl+wheel, Shift+1/2, idle hover | partly | Pan, wheel, zoom, fit and hover suppression exist. Local hover highlight (`localSelect`/`hover:false`) is missing. |
| 3 | Right click, long press, menu key pick (`contextPick`, `pick`, `secondaryGesture`) | partly | `pick` exists. `contextPick` and `secondaryGesture` are not read. |
| 4 | Camera commit (120 ms, flush before pointer/key) | partly | 120 ms trailing debounce exists. No flush before the next pointer or key action, and no hold while pressed. |
| 5 | In-place text edit (`textEdit`, 12..28 px clamp, follow pan/zoom, IME) | partly | A native overlay host exists. The 12..28 clamp and edge clamp are missing. The `textEdit` record shape does not deserialize into the native type. |
| 6 | Meta-layer fields read natively | exists (partial set) | Ignored: `contextPick`, `secondaryGesture`, `gestureCycle`, `localSelect`, `pickSelect`, `localDrag`, `releaseAfterMove`, `leftDragPans`, `rightDragPans`. |

---

## Shared finding: the brief's numbers vs the code

The brief's numbers do not all match the TS code. Record of what the code says:

| Constant | Brief | TS (reference) | Native |
|---|---|---|---|
| Touch travel before a held press is sent | 8 px | 8 px: `RC:70-71` `CANVAS_TOUCH_SLOP_PX = 8` | 8 px, but only in unwired `TouchSession` (`FW/👆️gesture/🖐️touch-session/🦀️.rs:7`) |
| Touch double tap | 350 ms, 24 px | 350 ms, 24 px: `RC:74` `CANVAS_DOUBLE_TAP = { windowMs: 350, slopPx: 24 }` | 300 ms, 24 px in unwired `TouchSession` (`touch-session/🦀️.rs:9-10`) |
| Mouse double click | (not stated) | Browser `dblclick` (`RC:387-389`), no own numbers | 400 ms, 4 px: `N/⌨️scene-input/🦀️.rs:549-552`; `N/🔤️text-field` `CLICK_MS`/`CLICK_DISTANCE` at `text-field/🦀️.rs:7-8` |
| Long press | 500 ms | 500 ms, slop 10 px: `R/🌐️World3dHost/🔗️instance-selection/🟦️.ts:908` `WORLD3D_SUGGESTIONS_LONG_PRESS_V1 = { holdMs: 500, slopPx: 10 }` | 450 ms in unwired `TouchSession` (`touch-session/🦀️.rs:8`). Slop 8 there, not 10. |
| Mouse pan/click travel | 8 px (brief) | 4 px: `TS/🗂️layers-session/🟦️.ts:19` `CANVAS_PAN_DRAG_THRESHOLD_PX = 4` | none (no pending-left logic natively) |
| Pick tolerance | (not stated) | 8 px: `TS/🎯️local-select/🟦️.ts:8` `LOCAL_PICK_TOLERANCE_PX = 8`; fixture `pointer-type.json` says touch radius 22 | 8 px for all pointers: `N/🖌️canvas2d/🎯️context-target/🦀️.rs:9` |

Conclusion for the brief: the 350 ms / 24 px double tap and the 500 ms long press are the TS numbers, not native. The 8 px touch slop is the same in both, but native only has it in code that nothing calls.

---

## 1. Pointer identity, touch, held press, long press, double tap

**Exists (native):**
- Pointer identity: `CanvasGestureSlots` keyed by `pointer_id` (`N/🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs:39-71`; `insert` 62-67, `take` 69-71, `get` 50-52). Read.
- Per-pointer dispatch: `canvas_pointer_button_into` (`N/⌨️scene-input/🦀️.rs:471`) and `canvas_pointer_move_into` (`:329`). Read.
- Second contact: `canvas_second_contact` (`⌨️scene-input/🦀️.rs:431-469`). It cancels the first pointer's gesture (`:441-443`) and inserts two pinch gestures (`:447-467`). Read.
- Pinch movement: `canvas_pinch_move` (`:407-426`) scales by distance ratio and anchors at the midpoint. Read.
- Palm guard: `canvas_palm_rejects` (`🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs:185-198`, `CANVAS_PALM_PEN_GRACE_MS = 400`). Read. Callers: none (grep `canvas_palm_rejects` in `R`, only definition lines).

**Differs / missing (native):**
- **Press is sent immediately, not held until travel.** `canvas_pointer_button_into` sends `canvasPointerDown` on press for Document gestures (`⌨️scene-input/🦀️.rs:543-557`). TS sends the touch press only after 8 px travel or lift (`RC:326` `held = {...}`; `RC:347-348` slop check then `pressHeld()`; `RC:353-373` lift path). Read both.
- **Second finger does not drop an unsent press.** TS: `RC:46-52` `pinchBegin` sets `held = null`, calls `pointerCancel`, sends no `pointerDown`. Native: `canvas_second_contact` sends a down first, then `cancel_canvas_pointer_gesture_into` emits `canvasPointerUp` with `release(..., true)` (`⌨️scene-input/🦀️.rs:204`). The guest sees down then cancel. The fixture `touch.json` row 3 expects `["cancel", "pinch"]` with no down (inferred from code order, not run).
- **Touch recogniser not wired.** `TouchSession` implements held press, slop 8, long press, double tap and pinch: `FW/🕹️interaction/👆️gesture/🖐️touch-session/🦀️.rs:7-11`, `down` 59, `moved` 77, `up` 112, `tick` 152. Search: `grep -rn 'TouchSession|LONG_PRESS_MS|DOUBLE_TAP_MS|touch_session' FW` returns only its own module, its `mod` wiring (`FW/🕹️interaction/👆️gesture/🦀️.rs:205-207`) and its tests. Conclusion: no caller on the canvas path (inferred from that search).
- **Touch recogniser in scene state is for node graph only.** `touch_gesture: GestureRecognizer` (`N/🗃️scene-state/🧯️surface-state-and-retirement/🦀️.rs:47`) is used only in `N/🧭️node-graph-and-tiled-map/🦀️.rs:152-168`. Read.
- **Long press: missing.** Searches over `N`, `Shell/🎯️targets/🧊️wgpu`, `Scenes/🎯️targets/🧊️wgpu` for `long_press|longpress|hold_ms|LONG_PRESS|press_timer|500.0` returned no canvas hits. TS: `WORLD3D_SUGGESTIONS_LONG_PRESS_V1` (500, 10 px) via `attachTouchContextMenuV1` (`TS/🟠️context-menu/🟦️.tsx:70`; `R/🧱️elements/👆️long-press/🟦️.ts:33-83`; `createLongPressV1` at `:4-28`). The "draws nothing" rule is TS `held` + `swallowed` (`RC:19-23`, `:326`).
- **Double tap on touch: missing on canvas.** TS `RC:369-373` (350 ms, 24 px, `tap` memory). Native canvas double-click is 400 ms / 4 px, mouse-only (`scene-input/🦀️.rs:549-552`, using `canvas_click` at `scene-state`), so touch taps do not produce `canvasDoubleClick` the TS way.
- **Left-press pick-on-click and left-drag pan: missing.** TS defers a left press until 4 px travel when `picksOnClick` or `leftDragPans` (`TS/🗂️layers-session/🟦️.ts:553-554`, `:562` `CANVAS_PAN_DRAG_THRESHOLD_PX`). Native sends down immediately (`scene-input/🦀️.rs:543-557`) and has no `picksOnClick`/`leftDragPans` read (grep `pickSelect|localSelect|leftDragPans|rightDragPans` in `R`: no hits).

**Smallest change set (for item 1):**
- `N/⌨️scene-input/🦀️.rs` (`canvas_pointer_button_into`, `canvas_pointer_move_into`): gate Document `canvasPointerDown` for `pointerType == touch` behind `TOUCH_SLOP_PX = 8` travel or lift; drop the down on second contact instead of sending it then cancelling.
- `FW/🕹️interaction/👆️gesture/🖐️touch-session/🦀️.rs`: change `LONG_PRESS_MS` 450 → 500 and `DOUBLE_TAP_MS` 300 → 350 to match TS, and wire it into canvas input (its `tick` and `next_deadline_ms` already exist for a host timer).
- `N/🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs`: call `canvas_palm_rejects` from the canvas button path.

**Fixture for a Rust test:** `TS/🧪️tests/🧫️fixtures/👆️touch.json`. Shape: array of `{ "id", "steps": [[op, pointerId, x, y] | ["wait", ms]], "calls": [string] }`. Ops: `down`, `move`, `up`, `menu`, `dblclick`, `wait`. Calls: `down x,y`, `move x,y`, `up x,y`, `cancel`, `pinch`, `menu x,y`, `double x,y`. Rust would need a small adapter from `calls` strings to `canvas_pointer_*` calls. Also useful: `RC`-side tests in `R/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️touch/🟦️.tsx` (the TS consumer).

**How Rust tests are wired here:**
- Scenes canvas test: `N/../../🧪️tests/🔬️wgpu-canvas2d/🦀️.rs` (`R/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs`). It imports `semio_renderer_wgpu_scene_render::{canvas_pointer_button_into, canvas_pointer_move_into, ...}` (line 6). Package for those functions: `semio-renderer-wgpu-scene-render` at `R/🎯️targets/🧊️wgpu/🪞️scene-render/📦️packages/🦀️rust/Cargo.toml`. Read the import line; package name from Cargo.toml.
- Touch recogniser unit tests: inside `FW/🕹️interaction/👆️gesture/🖐️touch-session/` (`mod tests` at its line 209 per grep) and `FW/🕹️interaction/👆️gesture/🧪️tests/🔬️unit/`. Gesture module wiring: `FW/🕹️interaction/👆️gesture/🦀️.rs:205-210` (`#[path = "🖐️touch-session/🦀️.rs"] mod touch_session;`). Crate path used elsewhere: `semio_framework::interaction::gesture::GestureRecognizer` (`N/🎭️scene-state/🦀️.rs:22`).

---

## 2. Pan, zoom, fit, idle hover

**Exists (native):**
- Middle-button pan: `canvas_pointer_button_into`, `pan = ... button == 1 ...` (`scene-input/🦀️.rs:508`). Read. TS `RC`-side equivalent `TS/🗂️layers-session/🟦️.ts:544`. Same rule.
- Space-drag pan: `canvas_space_held()` (`scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs:162-172`, set by `set_canvas_space_held`). Setter caller: `R/.../🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (grep `set_canvas_space_held(`). Read the grep result only. Matches TS `spaceHeldV1` (`TS/🧭️navigation/🟦️.ts:30-58`).
- `transformMove` utility pans on primary button: `scene-input/🦀️.rs:508`. Matches TS `:544`.
- Two-finger scroll pan: `canvas_scroll_into` Pan arm (`scene-input/🦀️.rs:757-785`, Pan arm `:769-772`). Matches TS wheel rule in `TS/🧭️navigation/🟦️.ts:21-28`.
- Wheel intent: `canvas_wheel_intent` (`scene-state/...canvas-gestures.../🦀️.rs:138-150`), constants `CANVAS_WHEEL_NOTCH_PX = 40` (`:133`), `CANVAS_WHEEL_SCROLL_HOLD_MS = 160` (`:134`). Matches TS `TS/🧭️navigation/🟦️.ts:16,18`. Pinch factor `(-dy/100).exp()` (`:141`) matches `TS/🧭️navigation/🟦️.ts:24` and fixture `wheel-intent.json` (1.1051709180756477 = exp(0.1)).
- Ctrl/meta wheel: pinch if fine, else notch (`:140-142`). Matches TS `:24`.
- Shift wheel pan: `canvas_wheel_intent` `shift` arm `:143-145`. Matches TS `:25`.
- Notch zoom: `canvas_wheel_into` factors 1.1 / 0.9 and clamp 0.05..32 (`scene-input/🦀️.rs:740-755`, literals at `:747`). Matches TS `TS/📷️camera-math/🟦️.ts:8-9` and `CANVAS_CAMERA_ZOOM_MIN/MAX` `:6-7`.
- Pinch zoom at pointer: `canvas_scroll_into` Pinch arm `:773-778`, anchor kept under pointer. Matches `zoomCameraAtScreen` (`TS/📷️camera-math/🟦️.ts:82-90`).
- Shift+1 fit all, Shift+2 fit selection: `N/../⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:507-509` (`("shift+1", false)`, `("shift+2", true)`). Read. Fit: `fit_canvas_2d` (`N/🎨️scene-render-entry/🦀️.rs:86-100`), padding `CANVAS_VIEW_FIT_PADDING = 32.0` (`:99`). Matches TS `TS/🧭️navigation/🟦️.ts:60-80` and `TS/🧭️navigation/`/`layers-session` `CANVAS_FIT_PADDING_PX = 32` (`layers-session/🟦️.ts:25`).
- Idle hover suppression: `canvas_wants_hover` (`scene-state/...canvas-gestures.../🦀️.rs:115-122`) reads `meta.hover`, `meta.gesture`, `meta.utility`. Used at `scene-input/🦀️.rs:356`. Matches TS `wantsHover` (`TS/🗂️layers-session/🟦️.ts:686-689`) and `TS/🧪️tests/🧫️fixtures/💤️idle-hover.json` (4 rows).

**Missing (native):**
- **Local hover highlight.** TS `hoverLocally` (`TS/🗂️layers-session/🟦️.ts:661-671`) highlights the hit layer when `localSelect` or `hover:false` is set and the utility is select-like, using `LOCAL_PICK_TOLERANCE_PX`. Native: no `localSelect` or `hover:false`-driven highlight. Searches: `grep -rln 'localSelect|pickSelect|gestureCycle' N` returns none. The native `hit` from `CanvasContextTarget` is used only for the context menu (`context-target/🦀️.rs:119`, `Shell .../🕹️input/...:148-150`).
- **Wheel deltaMode gating.** TS only pans/pinches pixel deltas (`TS/🧭️navigation/🟦️.ts:22-26` `pixels` flag). Native `canvas_wheel_intent` has no `deltaMode` input (`scene-state/...:138`). Inferred difference for line-mode wheels. The line-mode fixture row still matches by coincidence (delta 3 < 40 gives notch).

**Smallest change set (for item 2):**
- Add a local-hover path in `N/⌨️scene-input/🦀️.rs` (`canvas_pointer_move_into`): when `meta.localSelect` or `meta.hover == false` and utility is `select*`, compute the hit with `CANVAS_PICK_TOLERANCE_PX` and paint a highlight in `N/🖌️canvas2d/🦀️.rs`.
- Add `delta_mode` to `canvas_wheel_intent` and to the call sites `canvas_scroll_into`.

**Fixtures for Rust tests:**
- `TS/🧪️tests/🧫️fixtures/🎡️wheel-intent.json`: `{ "cases": [{ name, deltaX, deltaY, command, shift, scrolling, expected: {kind, ...} }] }`. Pure function, best first target: `canvas_wheel_intent` (+ `canvas_wheel_intent_at`). Consumed directly, no adapter needed except field renames.
- `TS/🧪️tests/🧫️fixtures/🧭️navigation.json`: `wheel` rows with `input`, `scrolling`, `intent`; plus `layers`, `all`, `selection` for fit bounds (`canvas_content_bounds` native, `context-target/🦀️.rs:142`).
- `TS/🧪️tests/🧫️fixtures/💤️idle-hover.json`: `[{name, meta, idle}]`. Feeds `canvas_wants_hover`, but native takes a `UiComponentSceneNode`, so the adapter builds a canvas with `layers_json` set to `[meta]`.

**Existing native test wiring:** `N/../🧪️tests/🔬️wgpu-canvas2d/🦀️.rs` (scene input and camera, imports at line 6). Camera ownership test: `R/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/📷️canvas-camera-ownership/🦀️.rs:326`. Package for `scene-state` functions: `semio-renderer-wgpu-scene-state` (`N/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml`).

---

## 3. Right click, long press and menu key: `contextPick`, `pick`, `secondaryGesture`

**Exists (native):**
- `pick` is read from the meta layer: `CanvasContextTarget.pick` (`N/🖌️canvas2d/🎯️context-target/🦀️.rs:28`), set in `context_target_of` (`:131`) and gated `.filter(|_| !gesture)`. Read.
- `context_pick(hit, selected)` (`context-target/🦀️.rs:172-174`) returns the hit unless it is already selected. Matches TS rule `contextPickV1`.
- Shell right-click flow: `context_menu_pick` (`R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/⌨️keyboard-and-palette/🦀️.rs:141-151`), called from `.../🔁️deferred-menus/🦀️.rs:390`. Read the call line only. Returns `(domain, granularity, id)`, the native `interactionSelect` input.
- Secondary press gate: `canvas_takes_secondary_presses` reads `secondaryPresses` (`scene-input/🦀️.rs:53-55`) and right presses are consumed unsent when false (`:504-506`). Matches TS `RC`-side `TS/🗂️layers-session/🟦️.ts:548` and `:363` (`takesSecondaryPresses = meta.secondaryPresses === true`).
- Canvas menu target: `surface_canvas_context_target` (`R/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs:124-132`) and `canvas_2d_context_target` (`N/🎨️scene-render-entry/🦀️.rs:79-82`).

**Missing / differs (native):**
- **`contextPick` flag: missing.** Grep `contextPick|secondaryGesture` over `R`, restricted to the wgpu trees (`N`, Shell, Interpreter): no native hits. TS declares it at `TS/🖍️layer-paint/🟦️.ts:17`. Fixture `TS/🧪️tests/🧫️fixtures/🖱️context-pick.json` rows 2-5 use `contextPick: true` with no `pick` object. Native would open the menu without selecting (no pick), so rows 2-5 differ.
- **`secondaryGesture`: missing.** TS declares at `layer-paint/🟦️.ts:19`. Fixture rows 6 use it. Native `canvas_takes_secondary_presses` reads only `secondaryPresses`.
- **Menu key picks nothing: partly.** TS `onContextMenuKey` (`TS/🟠️context-menu/🟦️.tsx:58-67`) passes `Number.NEGATIVE_INFINITY` so no layer counts as pointed. Native menu-key path not traced (I did not read the keyboard code path for `ContextMenu`/`Shift+F10`; grep `key_token == "contextmenu"` at `Shell .../📄️docs/🧰️window-actions-and-commands/🦀️.rs:116` is the only hit I read). Status: not verified.
- **TS-side gap (observation):** `TS/🟠️context-menu/🟦️.tsx:20` calls `sessionRef.current?.contextPick(x, y)` and `:42` calls `gestureTakesSecondary()`. Searches over `TS` for `contextPick(`, `gestureTakesSecondary(` found only the call sites (no definition). `consumeRightDragged` is defined (`TS/🗂️layers-session/🟦️.ts:503`). I did not check for a definition elsewhere in `R`. Status: not found in the Canvas2dHost tree.

**Smallest change set:**
- `N/🖌️canvas2d/🎯️context-target/🦀️.rs`: add `context_pick: bool` (from `contextPick`) and `secondary_gesture: bool` (from `secondaryGesture`) to `ContextLayer`/`CanvasContextTarget`; pick when `context_pick` even without a `pick` domain? (TS fixture says `contextPick` picks the hit; `pick` gives the domain; keep both.)
- `N/⌨️scene-input/🦀️.rs:504-506`: treat `secondaryGesture` as taking the right button.

**Fixture:** `TS/🧪️tests/🧫️fixtures/🖱️context-pick.json`. Shape: `{ description, rows: [{ id, meta: [objects], button?, menu, selected?, empty?, calls: [string] }] }`. Rust can encode `meta` directly as `layers_json` and check the returned `CanvasContextTarget` plus `context_pick`. Call names (`canvasPointerDown:context`, `interactionSelect:a`, `menu`) map to Shell action names.

**Existing Rust test wiring:** `N/🖌️canvas2d/🎯️context-target/🧪️tests/🔬️unit/🦀️.rs` via `#[path = "🧪️tests/🔬️unit/🦀️.rs"] mod tests;` (`context-target/🦀️.rs:176-178`). Package: `semio-renderer-wgpu-scene-render` (inferred from folder; not confirmed by Cargo.toml).

---

## 4. Camera commit: 120 ms, flush before next pointer or key

**Exists (native):**
- `CAMERA` delay constant: `schedule_scene_camera_dispatch` sets the deadline to `app_now_ms() + 120.0` (`N/📷️scene-camera-dispatch/🦀️.rs:96-112`, the `120.0` at `:108`). Read. TS equivalent `CAMERA_SYNC_DEBOUNCE_MS = 120` (`TS/🟢️shared/🟦️.tsx:3`).
- Trailing re-arm: `SceneCameraDispatchDeadlines::schedule` rewrites `at_ms` for the same host (`R/🧱️elements/🎞️Scenes/⏱️camera/🦀️.rs:105-118`, existing-record branch `:107-111`). Read. Matches TS `due()` re-arming (`TS/🟢️shared/🟦️.tsx:38-42`).
- Every camera writer schedules: pan (`scene-input/🦀️.rs:376`), pinch (`:419`), wheel (`:751`, `:783`), framing (`shape-fills-and-render/🦀️.rs:238`).
- Driver: `SceneCameraDispatchCursor::step` emits `Action(setCamera)` only once `record.at_ms <= now` (`R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/📷️scene-camera-dispatch/🦀️.rs:136-175`, action at `:162-172`, `scene_camera_action` at `:211-213`). Frame phase `SceneCamera` (`R/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs:321-345`, `begin` at `:327`). Read.

**Missing / differs:**
- **No flush before the next pointer or key action.** Searches: `grep -rn -i 'flush|held|pressed|pointer_was_down'` in `scene-input`, `scene-camera-dispatch` and `scene-state` returned no camera-flush or hold logic. TS `createCameraCommitV1` `flush()` (`TS/🟢️shared/🟦️.tsx:34-36`), `watch` flushes on any press and key (`:51-60`), and `held` suppresses commits during a press (`:19`, `:38-41`).
- **No hold while pressed.** TS fixture `camera-commit.json` row 2: a held drag with 900 ms gaps commits only once, on release (`[[1800, true]]`). Native reschedules each move and steps the cursor each frame; with a pause longer than 120 ms mid-drag, it commits while the pointer is still down. Inferred from `schedule` semantics (`⏱️camera/🦀️.rs:107-111`) and absence of a held check.
- **Commit timing depends on frames.** The cursor only advances in the `SceneCamera` frame phase, so a commit needs a frame to run (`frame-transaction/🦀️.rs:321-345`). Inferred; not measured.

**Smallest change set:** `N/📷️scene-camera-dispatch/🦀️.rs` (add `flush_scene_camera_dispatch(host_id)` that forces `at_ms = now`, and a held-pointer set consulted by `step`); call flush from `canvas_pointer_button_into` (down and up) and from the key handler before `canvasPointerMove`/key actions.

**Fixture:** `TS/🧪️tests/🧫️fixtures/🎥️camera-commit.json`. Shape: array of `{ name, steps: [["move"] | ["wait", ms] | ["down", "surface"|"outside"] | ["up"] | ["key", "repeat"?] | ["flush"] | ["blur"] | ["abandon"]], commits: [[ms, urgent]] }`. Native would need a fake clock (`app_now_ms` is injected in the tests at `Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs:468-471`).

**Existing Rust wiring:** `Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs:468-479` already drives `schedule_scene_camera_dispatch` and `SceneCameraDispatchCursor::begin`. Camera storage capacity test there. Package: `semio-renderer-wgpu-scene-state` (`N/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml`).

---

## 5. In-place text edit (`textEdit`)

**Exists (native):**
- Overlay host: `CanvasTextHost` (`N/🎭️scene-state/🔤️text-field/🦀️.rs:23`), with `canvas_text_sync(controller_id, surface_id, published, camera, inner, input)` (`:140-176`). Read. Keys/pointer: `canvas_text_key` (`:183`), `canvas_text_button` (`:305`), `canvas_text_move` (`:336`). IME: `canvas_text_ime_event` (`:250`), `canvas_text_ime` (`:444`). Read the signatures only.
- Constants: `CLICK_MS = 400`, `CLICK_DISTANCE = 4`, `BLINK_MS = 530` (`text-field/🦀️.rs:7-10`).
- Read site: `sync_text_overlay` (`N/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs:243-247`) reads `layer.text_edit` from the meta layer (`:244`). The field is declared at `N/🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs:417-418`.
- Follows pan and zoom: `overlay.placement(camera, [w, h])` (`text-field/🦀️.rs` in `canvas_text_sync`) and `TextOverlay::placement` (`FW/🖱️ui/🎬️scene/🔤️text-overlay/🦀️.rs:128-133`, `[zoom*a, zoom*b, zoom*c, zoom*d, zoom*(e-x)+w/2, zoom*(f-y)+h/2]`). Matches TS `textOverlayPlacement` (`FW/🖱️ui/🎬️scene/🔤️text-overlay/🟦️.ts:61-64`). The shared corpus `FW/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json` is already consumed by the native test `FW/.../🔤️text-overlay/🧪️tests/🦀️.rs:17-19` (`include_str!`-style).
- Native overlay host is therefore a candidate host: a native text field exists (`semio-renderer-wgpu-scene-state`), so no new native text widget is needed. The Interpreter text focus (`R/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/✍️text-and-table-focus/🦀️.rs`) is a separate focus owner; I did not trace how it routes to `canvas_text_active()`.

**Missing / differs:**
- **Clamp 12..28 px: missing.** TS `CANVAS_TEXT_EDIT_SCALE = { min: 12/14, max: 2 }` (`TS/🔤️text-edit/🟦️.tsx:19`), scale `clamp(zoom / openedZoom, min, max)` (`:40`). Searches: `grep -rn 'opened_zoom|openedZoom|14\.0|28\.0|CANVAS_TEXT_EDIT' N` returned none. Native `placement` uses the published overlay transform and the raw camera zoom (`text-overlay/🦀️.rs:128-133`), so text keeps growing past 28 px and shrinks below 12 px. The fixture `TS/🧪️tests/🧫️fixtures/🔤️text-edit.json` rows "far in, text stops at 28 px" (scale 2) and "far out, text stops at 12 px" (scale 0.857) would fail.
- **Edge clamp and hide: missing.** TS `canvasTextEditPlacementV1` keeps the field inside the drawing (`TS/🔤️text-edit/🟦️.tsx:22-29`) and sets opacity 0 when outside (`:27`, `:44-45`). Native: no equivalent (grep `outside|edge` in the text-field and scene-state files returned no placement clamp; inferred).
- **Shape mismatch (serde): likely never opens.** TS publishes `textEdit` as `{ x, y, text, multiline, name }` (`TS/🔤️text-edit/🟦️.tsx:5`, `:8-16`). Native parses that value as `TextOverlay` (`text-field/🦀️.rs:141`: `serde_json::from_value::<TextOverlay>(value.clone()).ok()`). `TextOverlay` requires `id`, `value`, `transform`, `style`, `label`, `actions` and denies unknown fields (`FW/🖱️ui/🎬️scene/🔤️text-overlay/🦀️.rs:80-104`). The parse would fail, `published` becomes `None` (`text-field/🦀️.rs:141`), and the field never opens. Inferred from serde rules, not executed. Verify with one test that feeds the TS record through `canvas_text_sync`.
- **IME: exists natively** (`canvas_text_ime_event` `:250`, `canvas_text_ime` `:444`). TS uses a DOM `textarea` and browser IME (`TS/🔤️text-edit/🟦️.tsx:93-118`, `nativeEvent.isComposing` `:109`). Native does not need a textarea.

**Smallest change set:**
- `N/🎭️scene-state/🔤️text-field/🦀️.rs`: accept the TS `textEdit` record shape (`x`, `y`, `text`, `multiline`, `name`) and map it to a `TextOverlay`, or add a Canvas2d-specific parser beside `serde_json::from_value::<TextOverlay>`.
- Same file: store `opened_zoom` at open, compute `scale = clamp(zoom/opened_zoom, 12/14, 2)`, apply to the transform, and clamp the centre with `inside()` (TS `text-edit/🟦️.tsx:22-27`).

**Fixture:** `TS/🧪️tests/🧫️fixtures/🔤️text-edit.json`. Shape: `{ description, view: {width,height}, field: {width,height}, anchor: {x,y}, opened: {x,y,zoom}, rows: [{ id, camera: {x,y,zoom}, centre: [x,y], scale, visible }] }`. Directly usable: rows give camera, expected centre, scale and visibility.

**Existing Rust wiring:** `N/🎭️scene-state/🔤️text-field/🧪️tests/🦀️.rs` (`overlay()` at line 5 includes the shared text-overlay corpus; tests `canvas_text_field_owns_keys_and_pointer_until_it_ends` at line 19 and `canvas_text_field_refuses_a_paste_beyond_the_limit_as_a_whole` at line 59). Package: `semio-renderer-wgpu-scene-state`.

---

## 6. Meta-layer fields read natively (`canvas_meta_layers`)

**Definition:** `FW/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧊️canvas-content/🦀️.rs:217-222`. `canvas_meta_layers(canvas) -> Vec<Value>` returns only records with `role == "meta"`, from the overlay of a manifest surface or from the folded layers. Read.

Search for the name: `grep -rn 'fn canvas_meta_layers' FW` returns this one definition. A repo-wide grep timed out, so I scoped to `FW` and `R`.

**Fields read natively (by file:line):**

| Field | Read at | Used for |
|---|---|---|
| `hover` | `N/🗃️scene-state/🖱️canvas-gestures.../🦀️.rs:108,117-120` (struct `CanvasHoverMeta`) | idle hover suppression |
| `gesture` | same `:110,120`; `context-target/🦀️.rs:69,130-131`; `N/⌨️scene-input/🦀️.rs:1205` | hover, menu pick gating, keyboard finish |
| `utility` | `gestures.../🦀️.rs:93,117`; `scene-input/🦀️.rs:508`; `scene-input/🦀️.rs:1203` | pan decision, hover, keyboard cursor |
| `secondaryPresses` | `scene-input/🦀️.rs:55` | secondary press gate |
| `pick` | `context-target/🦀️.rs:28,66,131` | right-click pick domain |
| `selectionIds` | `context-target/🦀️.rs:67,123` | selection for menu/fit |
| `gumball.selectionIds`, `gumball.active` | `context-target/🦀️.rs:33-36,68,123`; `canvas2d-host/🦀️.rs:48-64` (`GumballMeta`, `gumball_meta`) | gumball |
| `keyboardCursor {mode, finish}` | `scene-input/🦀️.rs:1202-1206` | keyboard cursor |
| `textEdit` (on the layer, `role == meta`) | `editor-ink-gumball.../🦀️.rs:417-418`; `shape-fills-and-render/🦀️.rs:244` | in-place text edit |

**Ignored natively** (searches over `R` for the names, wgpu trees and `FW` for the TS names):
- `contextPick`: none (TS `layer-paint/🟦️.ts:17`).
- `secondaryGesture`: none (TS `:19`).
- `gestureCycle`: none (TS `:27`; TS reads it at `TS/🗂️layers-session/🟦️.ts:696-698` and `TS/🧭️navigation/🟦️.ts:121-126`). Tab-cycle is not implemented natively.
- `localSelect`, `pickSelect`: none (TS `TS/🎯️local-select/🟦️.ts:51-54`).
- `localDrag`, `releaseAfterMove`: none (TS `layer-paint/🟦️.ts:21-23`).
- `leftDragPans`, `rightDragPans`: none (TS `layer-paint/🟦️.ts:12-13`).
- `selectionIds` is read natively, but the TS `canvasSelectedIdsV1` also reads `gumball.selectionIds` (`TS/🧭️navigation/🟦️.ts:82-91`); native does the same (`context-target/🦀️.rs:123`). Parity.

---

## Cross-cutting: which crate and test wiring each item uses

- Scenes input and camera: `semio-renderer-wgpu-scene-render` (`N/🪞️scene-render/📦️packages/🦀️rust/Cargo.toml`) re-exports `canvas_pointer_button_into`, `canvas_pointer_move_into`, `canvas_wheel_into`, `canvas_scroll_into`, `schedule_scene_camera_dispatch` etc. Existing test: `R/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs` (line 6 import).
- Scene state (camera dispatch, canvas gestures, wheel intent, text field): `semio-renderer-wgpu-scene-state` (`N/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml`). Tests: `N/🎭️scene-state/🧪️tests/🦀️.rs`, `N/🎭️scene-state/🔤️text-field/🧪️tests/🦀️.rs`.
- Canvas2d paint and context target: `semio-renderer-wgpu-canvas2d-paint` (`N/🖌️canvas2d-paint/📦️packages/🦀️rust/Cargo.toml`) and `N/🖌️canvas2d` tests (`context-target/🧪️tests/🔬️unit/🦀️.rs`).
- Canvas2d host (gumball): `semio-renderer-wgpu-canvas2d-host` (`N/🔄️canvas2d-host/📦️packages/🦀️rust/Cargo.toml`). Tests: `N/🔄️canvas2d-host/🧪️tests/🦀️.rs`.
- Shell pointer and menu pick: `semio-renderer-wgpu-shell-pointer` (`N/🖐️shell-pointer/📦️packages/🦀️rust/Cargo.toml`).
- Touch recogniser (unwired): `semio-framework` `interaction::gesture` (`FW/🕹️interaction/👆️gesture/🦀️.rs`), tests in `FW/.../👆️gesture/🖐️touch-session/` and `FW/.../👆️gesture/🧪️tests/🔬️unit/`.
- Module declarations: I could not confirm the `mod` line for `⌨️scene-input` or `📷️scene-camera-dispatch` (greps for `mod scene_input`, `#[path ... scene-input` returned nothing). Status: not verified; the functions are reached through the `semio_renderer_wgpu_scene_render` re-export.
- Shared TS fixtures to `include_str!` (path from `R`): `R/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/*.json` (TS-local). A Rust test would reach them across packages, so the cleaner option is a shared location under `R/🧪️tests/🧫️fixtures/` or a schema-first copy. CLAUDE.md asks for schema-first; keep one corpus.

## Fixture index (for Rust `include_str!`)

| Topic | Fixture (path from `TS` = `R/🧱️elements/📐️Canvas2dHost`) | Shape |
|---|---|---|
| 1 touch | `TS/🧪️tests/🧫️fixtures/👆️touch.json` | array `{id, steps, calls}` |
| 1 touch pointer type | `TS/🧪️tests/🧫️fixtures/👆️pointer-type.json` | `{cases: [{name, pointer, radius}]}` (touch radius 22) |
| 2 wheel (pure) | `TS/🧪️tests/🧫️fixtures/🎡️wheel-intent.json` | `{cases: [{deltaX, deltaY, command, shift, scrolling, expected}]}` |
| 2 navigation/fit | `TS/🧪️tests/🧫️fixtures/🧭️navigation.json` | `{wheel, layers, all, selection}` |
| 2 idle hover | `TS/🧪️tests/🧫️fixtures/💤️idle-hover.json` | array `{name, meta, idle}` |
| 3 context pick | `TS/🧪️tests/🧫️fixtures/🖱️context-pick.json` | `{description, rows: [{id, meta, button?, menu, selected?, empty?, calls}]}` |
| 4 camera commit | `TS/🧪️tests/🧫️fixtures/🎥️camera-commit.json` | array `{name, steps, commits}` |
| 5 text edit | `TS/🧪️tests/🧫️fixtures/🔤️text-edit.json` | `{view, field, anchor, opened, rows: [{camera, centre, scale, visible}]}` |
| 5 text overlay (native already uses) | `FW/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json` | `{placements, overlay, sessions, ...}` |
| 1 dblclick/tap numbers (TS only) | `RC` constants (no fixture) | `CANVAS_TOUCH_SLOP_PX=8`, `CANVAS_DOUBLE_TAP={350,24}` |

## Open items (not verified)

- Native menu-key path (`ContextMenu`, `Shift+F10`) and whether it skips the pick: not traced.
- Whether the TS `contextPick(x, y)` and `gestureTakesSecondary()` calls in `TS/🟠️context-menu/🟦️.tsx:20,42` have a definition elsewhere in `R`: not searched beyond the Canvas2dHost tree.
- Whether `canvas_text_active()` is consulted by the Shell keyboard before the text field gets keys: not traced.
- No test was run; all "differs" statements are from reading the code and fixtures.
