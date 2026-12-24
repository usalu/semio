# 🧭️ World3d native (wgpu) vs TypeScript parity audit

Read-only audit, 2026-12-22. No repo source edited, no build, no cargo, no modifying git command run.

## Roots and legend

| Short | Absolute root |
| --- | --- |
| `N` | `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine` |
| `NW` | `N/🎯️targets/🧊️wgpu/🧊️renderer` (native renderer, package `semio-renderer-wgpu`, `N/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/Cargo.toml`) |
| `WT` | `N/🧱️elements/🌐️World3dHost` (TypeScript reference, and the native target dir `WT/🎯️targets/🧊️wgpu/🦀️.rs`) |
| `WO` | `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world` (world state, authority, picks; package `semio-os-infinite-world-model` at `WO/🗃️model/📦️packages/🦀️rust/Cargo.toml`, host/bridge modules not verified to be in that package) |
| `FW` | `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🕹️interaction/👆️gesture` (pure `TouchSession`, package `semio-framework-interaction`) |
| `T` | `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END` |

Not used: `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost` is a different TS tree (different folder set, e.g. no `🔍️view-fit/🎥️flight.tsx`). The brief's TS root `WT` was used.

`T/gestures-1222.md` is the BIM editor gesture contract (chain tools, snaps, handles). It does not cover the 3D view items. `T/host-input-1222.md` is the contract that does (lines 7-20, 34-44, 74-122, 165-183).

## Summary

| # | Topic | Status |
| --- | --- | --- |
| 1 | Engagement contract | partly: fields and planner exist, `engagementGesture`/`engagementCycle` missing, move flush differs |
| 2 | Mouse orbit/pan | exists in production planner (matches hint); a testkit-only function maps middle to pan (drift) |
| 3 | Touch | partly: session exists, but 8 px press slop (TS 4 px), 450 ms long press (TS 500 ms), no two-finger orbit under claim, no three-finger pan |
| 4 | Shift+1 / Shift+2 fit | missing as a key route and flight; `apply_world3d_camera_fit` exists as an instant scene framing |
| 5 | Right click selects pointed instance | partly: a select-tool right press runs a pick; armed tools and touch long press do not |
| 6 | Camera commit 120 ms | missing for World3d: wheel and keys have no 120 ms settle (queue-drained instead) |
| 7 | Scene content and held picture | missing: lane parse defaults to empty, no last-complete hold, newer lease waits; content refs not needed on wgpu by contract |

## 1. Engagement contract

Status: partly.

Evidence, TS (read):
- Schema `WT/🧬️schema/🧭️engagement/🔣️.json`: fields `engagementSessionActive`, `engagementPlane`, `engagementDrag`, `engagementOnSelection`, `engagementGesture` (line 17, "Escape, Backspace and Tab belong to it"), `engagementCycle` (line 18). Pointer `$defs.pointer` requires `pane, position, unitsPerPixel, shiftKey, ctrlKey, altKey, metaKey`.
- Ray plane: `WT/📐️working-plane/🟦️.ts:16` `WORLD3D_PLANE_MIN_INCIDENCE = 0.02`; `raycastWorkingPlane` 25-42 returns `null` on miss or grazing; `unitsPerPixel` from two neighbour rays (41).
- Pointer sender: `WT/👆️pointer-and-drop/🔶️active-utility/🟦️.ts:99-103` `createCoalescingActionDispatcher` (one move in flight, equal-position dedupe); `:118` `clearPending()` before `worldPointerUp`; fixture `WT/🧪️tests/🧫️fixtures/engagement-pointer-order.json` case "discards a pending move when the utility commits" (`move, move, down` sends `move(-0.5)` then `down(0.5)`).
- Miss rule fixture: `WT/🧪️tests/🧫️fixtures/🖱️engagement-pointer.json` cases with `"position": null`; oracle `🖱️engagement-pointer-oracle.ts` asserts `hit === null`.

Evidence, native (read):
- Record: `WO/🌉️bridge/🎞️scene-bridge/🦀️.rs:394-400` `World3dSceneSelectionRecord` has `engagement_session_active`, `engagement_plane`, `engagement_drag`, `engagement_on_selection` only. Sync into state at 839-846.
- Planner: `WO/🧲️cursors/🦀️.rs:76` `WORKING_PLANE_MIN_INCIDENCE: f32 = 0.02` (= TS). Lines 93-94 reject `!(|incidence| >= 0.02)`. `plan_world3d_engagement_pointer` (111-135): for a button or move with no drag payload, `ground.map(...)?` returns `None`, so no action is planned on a miss (matches TS null path, 124-126).
- Publish: `WO/🧲️cursors/🦀️.rs:182-200` `publish_world3d_engagement_pointer` gates on `engagement_session_active`, window/surface/controller equality, and `world3d_declares_action`; writes `pane, position, revision, unitsPerPixel` and the four modifier keys.
- Orbit under engagement: `WO/🧵️interaction/⚙️authority-core/🦀️.rs:392-396` (`orbit_press = button && down && intent.alt`); `WO/🧵️interaction/📜️plan-and-publish/🦀️.rs:145-152` `world3d_left_press_orbits`. Matches `WT/🔗️instance-selection/🟦️.ts:526-530`.
- Move fold: `WO/🧵️interaction/🦀️.rs` `enqueue_world3d_event` calls `coalesce_tail_pointer_move` (`WO/🗃️model/🔖️interaction-transaction/🦀️.rs:481`) when `world3d_pointer_move_folds` holds (not lasso, not paint stroke) or on engagement hover. The queue is FIFO, so a folded tail move is still emitted before a later press or release.

Missing or differs:
- `engagementGesture` and `engagementCycle`: absent from the Rust record (`scene-bridge:394-400`) and absent from every Rust file under `/framework` (grep for `engagement_gesture|engagementGesture|engagement_cycle|engagementCycle`: no hit). TS uses them for the gesture bar (`WT/🟦️.tsx:540`) and the Tab/Escape/Backspace routing (`WT/📐️working-plane/🟦️.ts:80`). Contract line `host-input-1222.md:63` lists this as unverified/later batch.
- Pending move: TS DISCARDS the one pending (newest) move at press and at release; the brief says "flushed". The TS fixture is the contract: discard. Native does not discard: the folded tail move is emitted before the press (FIFO). Difference: one extra `worldPointerMove` before a `worldPointerDown` when a move is pending.
- Schema fields `revision` is sent by native but is not in the TS schema (extra key, not forbidden by the schema; flagged only).

Smallest change set: `WO/🌉️bridge/🎞️scene-bridge/🦀️.rs` (add two bool fields to the record and sync at 839-846), `WO/🧩️components/🦀️.rs` (selection flags near 187 and 412, if the gesture state is held there), `WO/🧵️interaction/🦀️.rs` (`enqueue_world3d_event`: drop a folded tail move when a press or release follows, to match `engagement-pointer-order.json`).

Fixtures for `include_str!`: `WT/🧪️tests/🧫️fixtures/engagement-gesture.json` (array of `{id, selection, steps: [[kind, x, modifiers]], events: [[action, x, y, modifier]]}`, includes the three touch rows and the middle-drag orbit row), `WT/🧪️tests/🧫️fixtures/engagement-pointer-order.json` (`[{id, steps, events}]`), `WT/🧪️tests/🧫️fixtures/🖱️engagement-pointer.json` (`{viewport, pickBounds, cases: [{id, active, declared, camera, target, point, position|null}]}`).

Test wiring: Rust tests are inline `#[cfg(test)] mod tests` (world-touch, touch-session) or integration files `N/🧱️elements/⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🌐️world3d-window-pointer-and-orbit-laws/🦀️.rs` (existing world3d laws, 168 lines). Existing: `world3d_pointer_down_law` (line 48). No existing Rust test for engagement gesture or cycle flags (grep: none).

## 2. Mouse while a tool is armed: orbit and pan

Status: exists in the production planner; one testkit-only function drifts.

TS reference: `WT/📐️working-plane/🟦️.ts:60-63` hint "Orbit: middle drag or Alt+drag. Pan: right drag or Shift+middle drag." Contract `host-input-1222.md:36` says the same. Plain left press on empty space orbits when no tool is armed (`WT/🔗️instance-selection/🟦️.ts:526-531`).

Native production (read):
- `WO/🧵️interaction/📜️plan-and-publish/🦀️.rs:154-160` `plan_world3d_drag`: button 0 unmodified -> orbit (2.0); button 1 plain -> orbit; button 1 + shift -> pan (1.0); button 2 with alt or meta (no shift) -> orbit; any other button 2 -> pan. This matches the hint exactly.
- Callers: `WO/🧵️interaction/⚙️authority-core/🦀️.rs:331` (right drag), `:435` (left orbit with button 0), `:521`, `:537`.
- Release path: `WO/🎛️host/📥️snapshot-and-input/🦀️.rs:450-456` button 2 and button 1 release each send `setCamera` via `orbit_camera_action`.

Drift (testkit only):
- `WO/🧵️interaction/🖱️pointer-and-picking/🦀️.rs:127-160` `handle_world3d_pointer_drag`, gated `#[cfg(any(test, feature = "testkit"))]` (line 127). Its rule: `button == 1 || (button == 2 && shift)` -> pan, `button == 2 && (alt || meta)` -> orbit. Middle pans here, which contradicts the hint. Production does not call it; a test built on it would lock the wrong mapping.

Existing test: `N/🧱️elements/⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🌐️world3d-window-pointer-and-orbit-laws/🦀️.rs:103-130` (orbit = right + alt/meta, comment at 103). I found no existing Rust assertion for middle-orbit, Shift+middle pan or plain right pan (grep of the file for `button` shows only button 0 and 2).

Source conflict noted: `WO/🧩️components/🦀️.rs:662-664` quotes a React `resolveWorldOrbitMouseButtonsIdle` with `MIDDLE: PAN`. That symbol is not in the TS tree (grep returns only `WT/🧪️tests/🧫️fixtures/📜️journal-sequences.json:40`, a comment). Treat the hint and `host-input-1222.md:36` as the contract.

Smallest change set: `WO/🧵️interaction/🖱️pointer-and-picking/🦀️.rs` (fix or delete the drift at 155-158; it is test-only), add one test in the world3d laws file for middle and Shift+middle.

Fixture: none exists for mouse mapping; `WT/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json` has `gestures` rows (`navigation`/`orbit` rows) that could be read (not inspected row by row).

Test wiring: `world3d-window-pointer-and-orbit-laws` integration test in package `semio-renderer-wgpu-engine-canvas` tests folder; package name not read (inferred location only).

## 3. Touch

Status: partly.

What `NW/🛎️frame-actions/🎮️interaction-state/🖐️world-touch/🦀️.rs` does today (read):
- Per-surface `TouchSession` (thread-local `SESSIONS`, line 11). Profile applied on the first finger (`feed`, 54-62): `one_finger_orbit`, `long_press` from `PluginShellHooks::touch_profile` (`interaction-state/🦀️.rs:56-57`; default `one_finger_orbit: false, long_press: true, hit_px: 0` at `N/🛂️manifest/🧱️app-surface/📱️shell-hooks/🦀️.rs:144`).
- Steps to intents (`intents_of`, 108-131): `Press` -> `pointer_button` down (shift if additive); `Drag` -> `pointer_move` with button 0; `Release` -> `pointer_button` up; `Orbit` -> `pointer_move` button 2 with alt (orbit); `Camera(pinch)` -> wheel dolly plus `pointer_move` button 2 with shift (pan), via `pinch_navigation`; `LongPress/Tap/DoubleTap` -> plugin gesture, not an intent.
- Applied in `apply` (134-145) through `enqueue_world3d_event`, so touch uses the mouse path.
- Vortex suggestion hold (`hold_contact` 16-33, `due_holds` 36-42, `next_deadline_ms` 73-80, `merge_wake` 83-89, `due` 92-101) uses `WORLD3D_SUGGESTIONS_HOLD_MS = 500` and slop `10` (`WO/🖱️pointer-and-picking/🦀️.rs:99,102`), matching `WT/🔗️instance-selection/🟦️.ts:908`.
- Pure state machine `FW/🖐️touch-session/🦀️.rs`: `TOUCH_SLOP_PX = 8.0` (line 7), `LONG_PRESS_MS = 450.0` (8), `DOUBLE_TAP_MS = 300`, `DOUBLE_TAP_SLOP_PX = 24`, `STALE_CONTACT_MS = 3000`. Press forwarded when a finger moves beyond slop (85-91). Lift without long press emits Press, Release, Tap (120-133). Two fingers: `PinchBegin` -> `Phase::Camera` (65-70); a pinch step is `Camera` (80-81). Long press at 450 ms (93-96, tick 152-160).

TS reference (read):
- `WT/🧪️tests/✌️two-finger-orbit/🟦️.ts:24-34`: with the one-finger press claimed, two fingers orbit "as three orbits by one finger" (`applyWorldOrbitClaimedTouch(..., 2, ...)`). Lines 36-50: three fingers pan, two fingers spread zoom.
- `WT/🧪️tests/👆️touch-orbit/🟦️.ts:6-30`: a claimed press withholds one-finger orbit and restores it on release.
- Claim: `WT/🟦️.tsx:142-152` `claimTouchPressRef`; long press/context menu `attachTouchContextMenuV1` at `WT/🟦️.tsx:155` with `WORLD3D_SUGGESTIONS_LONG_PRESS_V1 = {holdMs: 500, slopPx: 10}` (`WT/🔗️instance-selection/🟦️.ts:908`); `createLongPressV1` in `WT/../👆️long-press/🟦️.ts:4-23`.
- Press after 4 px on 3D: contract `host-input-1222.md:78` ("the press is sent after 4 px or on lift; the camera no longer turns with it"). The 4 px constant is `WT/🔗️instance-selection/🟦️.ts:555` (`> 4`, drag vs click).

Numbers, native vs TS:
- Press slop: native 8 px (`touch-session:7`); TS 3D 4 px (contract line 78). DIFFERS by 4 px.
- Long press: native 450 ms (`touch-session:8`) for the plugin `LongPress` gesture; TS 500 ms for the context menu and suggestions (`instance-selection:908`). DIFFERS by 50 ms. Native holds at 500 ms for suggestions only (`pointer-and-picking:99`).
- Two fingers: native always `Camera` (dolly + shift pan). TS with a claimed press: orbit. MISSING.
- Three fingers: native has no three-finger branch (`GestureRecognizer` in `N/…/framework gesture/🦀️.rs:69-130` consumed only as `Single`, `PinchBegin`, `Pinch`, `PinchEnd` in `touch-session:63-72` and `:80-81`). Inferred from the code, not run. MISSING pan.
- Claim: native has no claim concept; the suggestions hold is the only claim-like step. MISSING.
- Lift without drag: native emits Press + Release + Tap (125), TS "on lift" matches.
- Gesture bar and two-finger orbit: `host-input-1222.md:121` says "wgpu host: no gesture bar, touch hold, long press or two-finger orbit". The code has a long press (450 ms) and a 500 ms suggestions hold, so that contract line is stale for those two; the gesture bar and two-finger orbit remain missing.

Smallest change set: `FW/🖐️touch-session/🦀️.rs` (add claim input to `down`, two-finger orbit branch in `PinchBegin`, a three-pointer pan branch, set slop to 4 px for 3D or a per-profile slop, and long press 500 ms), `NW/…/🖐️world-touch/🦀️.rs` (feed claim flag from the press decision, add `Orbit` for two fingers, change `intents_of`), `NW/…/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (`touch_profile` gains `claimed`).

Fixtures: framework `FW/🧪️tests/🧫️fixtures/🖐️touch-session.json` (already `include_str!`, line 284; shape `{session: [{name, oneFingerOrbit, longPress, events, steps}], orbit: [...]}`); TS `WT/🧪️tests/🧫️fixtures/engagement-gesture.json` (three touch rows).

Test wiring: `FW/🖐️touch-session/🦀️.rs` inline tests (`mod tests` at 208-, fixture at 284, cargo package `semio-framework-interaction`). `world-touch` inline tests (`🖐️world-touch/🦀️.rs:147-237`, four tests) mounted through `#[path]` at `interaction-state/🦀️.rs:9-10`, compiled in package `semio-renderer-wgpu`.

## 4. Shift+1 / Shift+2 zoom to fit, 200 ms flight, reduced motion

Status: missing as a key route and flight. A fit primitive exists.

TS (read):
- Keys: `WT/🔍️view-fit/🎥️flight.tsx:27-48` listens for `keydown`; scope from `canvasFitKeyScopeV1` (`N/🧱️elements/📐️Canvas2dHost/🧭️navigation/🟦️.ts:76-80`: `Digit1` -> all, `Digit2` -> selection, Shift required, no Ctrl/Meta/Alt, pointer over host or focus inside).
- Bounds: `WT/🔍️view-fit/🟦️.ts:11-36` `worldFitBoundsV1` from mesh vertices under instance scale/rotation/place (selection) or the drawn group (all, `flight.tsx:34-35`).
- Flight: `WT/🔍️view-fit/🟦️.ts:7` `WORLD_VIEW_FIT_MS = 200`; `:38-41` `worldViewFitShareV1` smoothstep `s*s*(3-2s)`, reducedMotion -> share 1; `flight.tsx:49-65` per-frame lerp of target, position, zoom; `onFitted` at 64.
- Contract: `host-input-1222.md:44` ("200 ms, at once under reduced motion, pose published like a user move").
- Fixture: `WT/🧫️fixtures/🔍️view-fit.json` (top-level, shape `{meshes: [{id, data: {positions, normals, indices}}], instances: [{id, meshId, position, ...}]}`; expected outputs were not inspected).

Native (read, grep):
- No `Digit1`/`Digit2` route in `N` or `WO` (only keycode tables at `N/🔨️modules/🖱️ui/🖥️host/📡️event/🦀️.rs` lines 460-461, 535-536, 615-616 in the framework tree). No shift-digit handler.
- Fit primitive: `WO/🌉️bridge/🎞️scene-bridge/🦀️.rs:326-332` `apply_world3d_camera_fit` (`frame_orbit_to_bounds`, zoom for parallel cameras). Stepped after snapshot by `NW/🧊️renderer/🧠️app-runtime/🦀️.rs:710-711` `step_world3d_camera_fit_after_snapshot`. This is scene framing, instant, not key-triggered.
- No 200 ms flight, no reduced-motion input, no selection-bounds source from mesh vertices in native fit (not searched further than `fit` names).

Smallest change set: `NW/…/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (keyboard route for Digit1/Digit2 with Shift, scoped to hover/focus, near `board2d_key` at 177), `WO/🌉️bridge/🎞️scene-bridge/🦀️.rs` (new fit request carrying scope and a `flight` with `started_ms`), `WO/🎥️camera-and-retirement` (per-frame lerp in `step_world3d_camera_fit`, 200 ms, instant when reduced motion), `WO/🎛️host/🦀️.rs` for the key scope inputs.

Test fixture for `include_str!`: `WT/🧫️fixtures/🔍️view-fit.json` (above). Pure math check: `worldViewFitShareV1` values at 0, 100, 200 ms and reduced motion.

Test wiring: none for fit keys in Rust (no `Digit1` in `NW` tests; grep matched nothing relevant).

## 5. Right click and menu key: select the pointed instance first

Status: partly.

TS (read):
- `WT/📐️working-plane/🟦️.ts:70-85` `world3dContextPickV1`: right button or ctrl-click; raycasts the instance at the press (no hover needed, so long press works); no pick when no domain, gesture running, component selection, or already selected; otherwise `contextPickV1` returns `{action: "interactionSelect", args: {domainId, targets, merge: "replace", method: "pick"}}` (`N/🗣️Interpreter/🖱️surface-menu/🟦️.ts:77-80`).
- Contract `host-input-1222.md:171-174`: "an unselected element is selected (with its group), a selected one and empty space leave the selection, then the menu opens. Shift+F10 and the menu key pick nothing and open the selection's menu."
- Conflict: `WT/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json` `secondaryContextGesture: {button: 2, selectionDispatches: 0}`. The fixture says no selection dispatch on the secondary gesture; the code and contract say one. The fixture scene may already have the instance selected. Not resolved here; report both.

Native (read):
- Right press (button 2, down): `WO/🧵️interaction/⚙️authority-core/🦀️.rs` ~299-310 sets `right_press` and calls `plan_world3d_non_primary_press_pick` (`WO/🧵️interaction/📜️plan-and-publish/🦀️.rs:134-142`), which only runs when `active_utility == "select"` and not component/vertex mode, and creates a `WorldInteractionActive::Pick` with the instance purpose and merge from modifiers. The completion that publishes `interactionSelect` was not traced step by step (inferred).
- Menu target: `WO/🧵️interaction/🖱️pointer-and-picking/🦀️.rs:82-95` `resolve_world_context_menu_target` reads HOVER state (`hovered_vortex_id`, `hovered_component_object_id`, `local_hover_id`), not a fresh pick. `:115-127` `world3d_context_menu_surface`: its comment says "no target-recording dispatch precedes the menu".
- Keyboard: no native Shift+F10 or ContextMenu key route found (grep `F10`, `ContextMenu` in `WO`/`NW`: only keycode tables and overlay kinds).

Missing or differs:
- Armed tools (non-select utilities): native plans no pick (line 135 returns None). TS `world3dContextPickV1` does not check the utility, only `domainId`. DIFFERS for armed tools.
- Touch long press: native has no pick, so the menu target is stale hover. TS raycasts at the press point. MISSING.
- Shift+F10 and menu key: TS opens the selection menu; native routing not found. MISSING (inferred).

Smallest change set: `WO/🧵️interaction/⚙️authority-core/🦀️.rs` (make the secondary press pick for any utility, not only `select`), `WO/🧵️interaction/🖱️pointer-and-picking/🦀️.rs` (`world3d_context_menu_surface` should take the pick result, not hover), `NW/…/🎮️interaction-state/🦀️.rs` (touch long press pick at the press point), keyboard route in `NW/…/🛎️frame-actions/🦀️.rs`.

Fixture: `WT/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json` (`secondaryContextGesture`); 3D context-pick test rows in TS `WT/🧪️tests/🖱️context-pick/🟦️.ts` (7 rows, a TS test file, not a JSON fixture; 2D rows in `N/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️context-pick/` use `🧫️fixtures/🖱️context-pick.json`).

Test wiring: Rust tests for the context-menu surface are not found under `WO` (grep `world3d_context_menu_surface` in tests: not checked beyond the name); `resolve_world_context_menu_target` has no unit test in the file (not verified).

## 6. Camera commit: 120 ms after movement, and before the next pointer or key action

Status: missing for World3d.

TS (read):
- `N/🧱️elements/📐️Canvas2dHost/🟢️shared/🟦️.tsx:3` `CAMERA_SYNC_DEBOUNCE_MS = 120`; `:6-12` `CameraCommitV1` (`due`, `flush`, `abandon`, `pending`). Test `N/🧱️elements/📐️Canvas2dHost/🧪️tests/🎥️camera-commit/🟦️.ts:11` ("waits 120 ms of quiet"), fixture `🧫️fixtures/🎥️camera-commit.json` next to it.
- World3d: `pointer-gestures.json` `cameraDebounceMs: 120` (read). Doc at `WO/🧩️components/🦀️.rs:664-668`: wheel and keys debounced, drag released immediately.

Native (read):
- Release: `WO/🎛️host/📥️snapshot-and-input/🦀️.rs:450-452` returns `orbit_camera_action` (immediate `setCamera`). Matches the TS release path.
- Settle: `WO/🧵️interaction/⚙️authority-core/🦀️.rs:95-97` documents "a DRAINED queue is this lane's settle point — React's CAMERA_SYNC_DEBOUNCE_MS", with `camera_sync.owed` set at 264-266 and `world3d_interaction_front_generation` (`WO/🧵️interaction/🦀️.rs` ~396-409) emitting the settle when no intent is queued. There is no timer. A wheel burst is committed each time the queue drains (per frame), not after 120 ms quiet.
- Wheel: `NW/🛎️frame-actions/🎮️interaction-state/🦀️.rs:355-380` `apply_scene_wheel` enqueues the World3d wheel without setting a deadline. The only 120 ms write in this path is for NodeGraph at line 378 (`wheel_zoom_deadline_ms = app_now_ms() + 120.0`). The Canvas/Scenes camera has its own 120 ms in `N/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/📷️scene-camera-dispatch/🦀️.rs:105-110` (`schedule_scene_camera_dispatch`), which is not World3d.
- Keys: no World3d key path to camera commit (see item 4).

Missing: World3d wheel and key camera commit with the 120 ms trailing debounce. The drained-queue settle is a different rule (per frame, not per quiet period).

Smallest change set: `WO/🧵️interaction/⚙️authority-core/🦀️.rs` (add a World3d wheel deadline, e.g. `wheel_camera_deadline_ms = now + 120`, and settle only when it passes or on release/next pointer or key), `NW/🧊️renderer/🧠️app-runtime/🦀️.rs` (wake the frame at the deadline, as `pending_camera_dispatch_deadlines_ms` does for Scenes, which is not present in the World3d path), `NW/…/🎮️interaction-state/🦀️.rs:355-380` (set the deadline for World3d wheel).

Fixture: `WT/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json` (`cameraDebounceMs: 120`, `secondaryContextGesture`, `gestures` with the setCamera debounce rows); `WT/🧪️tests/🧫️fixtures/📷️camera-sync.json` (`pose` plus cases with `publications`).

Test wiring: Scenes version tested in `N/🧱️elements/🎞️Scenes/🧪️tests/...` (not inspected). No World3d 120 ms test found (grep `120` in `WO` tests: only unrelated constants).

## 7. Scene content sent once, and the held picture while lanes page in

Status: missing (lane hold); content references not needed on wgpu by contract.

Content references (`T/mesh-resources-1222.md`, read):
- Contract: content key `<fnv1a64 16 hex>.<bytes>`; reference `meshes` lane entry `{id, content}`; `contentSupportOffset` = 1 on React, 0 on wgpu, where the guest inlines each reference as `data` "once per prepared scene" (quoted from the contract, "wgpu today: offset 0").
- Framework schema: `FR/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧬️schema/🔣️.json` declares `contentSupportOffset`; its test `…/🧪️tests/🦀️.rs:21` asserts the value. (FR = `/Users/ueli/Documents/semio/🧰️framework`.)
- TS paging: `N/🧱️elements/🔌️PluginRuntime/🚚️scene-paging/🟦️.ts:20` writes `offset: WINDOW_RESOURCE.contentSupportOffset` for each served body.
- Native: no `framework.scene.content`, `setWindowResourcePage`, or `sceneSupportKey` in `N` renderer Rust (grep, not in tests). Consistent with the contract (wgpu receives inline data). Not verified end to end.

Held picture (`T/host-surfaces-1222.md` Part 1, live TS only):
- TS: `N/🧱️elements/🗣️Interpreter/🖼️surface-views/🟦️.tsx` `PagedSurfaceView` keeps the last complete scene (spine and lanes as one pair) and shows it until the successor completes; an outdated load is dropped. Fixture `N/🧱️elements/🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes/🔣️held-scene.json` (`{cases: [{name, steps: [{publish: "inline"|"markers"|"page", scene, segment?, page?, shows, busy}]}]}`), with case 2 "a paged successor keeps the complete scene until its last page" and case 3 "a newer revision drops the outdated load".

Native (read):
- Lane parse: `WO/🎛️host/🔄️sync-and-overlay/🦀️.rs:115-141` `step_world3d_scene_bridge`, phase `Parse`: `meshes_json` parsed with `unwrap_or_default()` (139), `instances_json` with `unwrap_or_default()` (140), camera `.ok()` (141). An unparseable or missing lane becomes an empty list, not a hold. Phases in `WO/🌉️bridge/🎞️scene-bridge/🦀️.rs:470-476`: `Parse, ScalarAttributes, Meshes, Pages, Close`.
- Dropping: instances whose mesh is missing are removed (`:172` retain), so a partial mesh lane removes instances.
- Snapshot pages: lease `page_count` (`scene-bridge:763`, `world3d_snapshot_begin` refuses 0); `WO/🎛️host/📥️snapshot-and-input/🦀️.rs:34-60` applies the staged snapshot only at `page == page_count`, so the old picture stays until a complete snapshot applies. That part is the only hold.
- Newer lease: `snapshot-and-input:37-42` starts a new cursor only when `snapshot_apply.is_none()`, so an older in-flight cursor finishes first; a newer revision does not drop it (TS drops it).
- No completeness gate on the lanes (`mesh`, `instances`, `camera`, `scalarField`, `vortex`, etc.) before Parse commits. Inferred from the code; the publish step at `scene-bridge:763-775` was not traced to the renderer commit.

Missing or differs:
- No last-complete hold for lanes at parse (empty lanes replace the picture).
- Newer lease does not supersede an in-flight older lease (TS: drop).
- Content references: not required for wgpu (contract), so not a gap for this parity item.

Smallest change set: `WO/🎛️host/🔄️sync-and-overlay/🦀️.rs` (Parse: on lane parse failure or missing lane return the previous complete scene; hold a `complete` flag), `WO/🌉️bridge/🎞️scene-bridge/🦀️.rs` (drop an outdated cursor when a newer lease arrives), `WO/🎛️host/📥️snapshot-and-input/🦀️.rs:37-42` (allow supersede).

Fixture for `include_str!`: `N/🧱️elements/🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes/🔣️held-scene.json` (TS, live side). For a Rust mirror, copy the cases into a new file under the world host tests folder, because the existing file is TS-only.

Test wiring: Rust world host tests `WO/🎛️host/🧪️tests/🔭️unit-2/🦀️.rs` and `WO/🎛️host/🧪️tests/📜️journal-sequences/🦀️.rs` exist (names read from the file list, contents not read). Package for the host not verified.

## Searches run

- `find` of `WT`, `WO`, `NW`, `FW` for `*World3dHost*`, `*wgpu*`, `*world3d*`, `*orbit*`, `*touch*`, `*engagement*`.
- `grep -rn -E` over `N` and `FR` for `engagementSessionActive|engagementPlane|engagementDrag|engagementOnSelection|engagementGesture|engagementCycle|worldPointerDown|worldPointerMove|worldPointerUp|interactionSelect|worldPick|WorldTouch|world_touch|worldTouch`.
- `grep -rn` for `WORKING_PLANE_MIN_INCIDENCE|MIN_INCIDENCE|0\.02`; `WORLD3D_SUGGESTIONS_HOLD|LONG_PRESS|TOUCH_SLOP|slop`; `CAMERA_SYNC|DEBOUNCE|app_now_ms\(\) \+ 120|120\.0`; `Digit1|Digit2|Key::Digit|fit_all|zoom_to_fit|worldFit|WorldFit|flight|FIT`; `contentSupportOffset|framework\.scene\.content|setWindowResourcePage|sceneSupportKey`; `F10|ContextMenu|MenuKey|right_press_point|interactionSelect|contextMenu`.
- Read: all anchors above, `T/host-input-1222.md` (grep for World3d terms plus targeted sed reads), `T/host-surfaces-1222.md`, `T/mesh-resources-1222.md` (head), `T/gestures-1222.md` (preview only, BIM).
- Existing tests read: `world-touch` inline tests, `touch-session` inline tests, EngineCanvas `world3d-window-pointer-and-orbit-laws` (grep of matching lines), `two-touch-gestures-and-hover` (grep only; 2D map and board, not World3d).

## Read vs inferred

Read directly: all cited TS and native lines, the four TS fixtures named above, the host-input contract sections, world-touch and touch-session code.

Inferred, not verified: that the TS `CameraCommit` and held-scene behaviour match the native queue-drained settle beyond what is quoted; the FIFO emission order of a folded move before press (from the queue type, not executed); no three-pointer branch in `GestureRecognizer` (from match arms, not run); that the pick on right press publishes `interactionSelect` (completion not traced); the test wiring package names for the EngineCanvas and world-host tests.

## Not run

No cargo, no build, no test run, no repo command, no git write. Nothing compiled. The fixture expectations were not run against either side.

## Ticket and contract drift to fix in the docs

- `T/host-input-1222.md:121` says the wgpu host has no long press or touch hold. The code has both (450 ms long press, 500 ms hold). Only the gesture bar and two-finger orbit are missing.
- `T/host-input-1222.md:78` says 4 px for 3D press; native uses 8 px.
- `T/host-input-1222.md:165-175` context pick: TS selects first, but `pointer-gestures.json` `secondaryContextGesture.selectionDispatches: 0` contradicts it. Decide one.
- The brief says "final position flushed before press/release"; TS discards the pending move (`engagement-pointer-order.json`). Use the TS fixture as the contract.
- `NW/…/🎛️host/🧪️tests` contains no world3d camera-commit or view-fit test; add with the fixes.
