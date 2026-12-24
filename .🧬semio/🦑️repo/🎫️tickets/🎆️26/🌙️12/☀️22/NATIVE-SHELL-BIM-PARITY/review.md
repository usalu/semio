# Review of the uncompiled wgpu shell changes (static reading only)

Nothing was compiled or run. Paths are under `/Users/ueli/.frz-native/tree`.
R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, S = `R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`,
W = `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world`, I = `R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs`.

## Findings, most severe first

### 1. Menu key and Shift+F10 never open a context menu on a 3D view
- `S/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs:510` (function at `:717`).
- Input: focus on a 3D window, no marker hovered, Shift+F10 or the menu key.
- Result: `world3d_suggestions_request(.., true)` answers `Some(None)` for any 3D view, so `open_world3d_suggestions_at` shows "no marker is focused" and returns `true`. `open_context_menu` is never reached.
- The contract (host-input, "Keyboard route fixed") asks for the context menu unless a marker is focused. The hold path was adapted (`🔁️deferred-menus/🦀️.rs:96` tests for `Some(None)`), the keyboard path was not. The path is unchanged from base: a missed requirement, not a regression.
- Confidence: high.

### 2. A held finger opens the context menu in the middle of a stroke that was already sent
- 3D: `W/🧲️cursors/✌️claimed-touch/🦀️.rs:8` (press slop 4 px) against `WORLD3D_SUGGESTIONS_HOLD_SLOP_PX` = 10 px; `hold()` at `:102` only acts on a `Held` press.
  - Input: armed tool or select, finger moves 5-10 px (press and drag are sent), then rests until 500 ms after landing.
  - Result: the hold still fires. `claimed.hold()` does nothing on a `Sent` press, no cancel is sent, and `open_context_menu` runs over the running drag, including `world3d_context_pick` (changes the selection when no gesture flag is published yet). Lifting then completes the drag.
- 2D: canvas press slop is 8 px (`TOUCH_SLOP_PX`, `⌨️scene-input/🦀️.rs:202`), the long-press slop is 10 px (`👆️text-touch/🦀️.rs` `SLOP_PX`).
  - Input: finger moves 8-10 px and rests.
  - Result: the started stroke is cancelled (`I:65`) and the menu opens.
- Contract: a held finger draws nothing; a travelled finger draws.
- Confidence: high for the paths; how often real fingers stop in that band is not measured.

### 3. A dropped canvas camera record leaves a wake-up deadline that never clears
- `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/📷️scene-camera-dispatch/🦀️.rs:244-257` and `:105`.
- Input: wheel-zoom a canvas; within 120 ms its scene stops being the presented one without a press or key (guest republish that changes the document node or window generation, the window hidden by an effect or agent focus change).
- Result: `valid` is false, so the cursor only marks the record processed. `commit.tick` is never called, `SCENE_CAMERA_OWED[host].at_ms` stays in the past, `next_scene_camera_deadline_ms` reports it forever and `merge_wake` makes it "due now" after every frame: the idle app spins until the next press or key (or the host is retired).
- Second half: the flush that then runs gets `None` from `owed_camera_action` (`:109`) on an owner mismatch and still calls `commit.flush()` (`:134`), so that camera is lost.
- Confidence: high that an invalid record leaves the deadline; medium on how often the record is invalid.

### 4. Keys that dispatch directly overtake the pending camera
- `I:95` (`flush_pending_cameras`), `I:818`; direct dispatch in `⌨️keyboard/🦀️.rs` (app keybindings, engagement Enter, edit verbs).
- Input: orbit or wheel-zoom, then within 120 ms press a bound key whose action runs through `dispatch_action` (not the gesture keys).
- Result: the flush only writes `setCamera` into the input queue, which a later frame drains. `handle_key` then awaits the guest directly in the same event, so the guest gets the key's action first and acts on the old view. Gesture keys and canvas/world presses use the queue and are ordered correctly. The same split lets a queued `gestureNext` (Tab) be overtaken by a following direct `engagementSubmit` if no frame drained in between.
- Confidence: high for the order with the camera; low for Tab then Enter.

### 5. Gesture bar on a 3D view without an interaction domain does not work
- `S/🍱️view-chrome/🎛️gesture-bar/🦀️.rs:153` and `:167`.
- Input: touch, select tool, tap an element in a 3D scene whose selection lives only in the world's `selected_ids`.
- Result: `selected` reads only `input.interaction_selection`, so "Add to selection" / "Clear selection" never appear. Where the bar shows because another domain has a selection, Clear always sends `clearSelection`; React sends an empty `worldPick {granularity, id: null, merge: "replace"}` for a domain-less scene (`🌐️World3dHost/🟦️.tsx:551`), and the contract says the same.
- Related: `selected` is not per window, so a selection made anywhere (a tree, another window) puts the bar on every canvas window.
- Confidence: high on the missing `worldPick`; medium on how common domain-less scenes are.

### 6. A key press or second pointer commits the camera in the middle of a camera drag
- `I:818` and `I:449`; `flush_scene_cameras` (`📷️scene-camera-dispatch/🦀️.rs:125`) and `world3d_flush_camera_actions` ignore whether the surface is pressed.
- Input: during an orbit or pan drag, press any key (every non-repeat KeyDown, before it is mapped, so modifiers too if the host delivers them), or put a second finger down.
- Result: `setCamera` (and `noteWorldNavigation`) is sent mid-drag and `camera_sync.start` is reset.
- The contract wants the camera ahead of the next key, but also no commit during a drag.
- Confidence: high for the code; medium that it matters.

### 7. The in-place edit field keeps the keyboard when its canvas stops being painted
- `R/🎯️targets/🧊️wgpu/🎭️scene-state/🔤️text-field/🦀️.rs:265` (`canvas_text_sync`), `:322` (`canvas_text_retire`), `:337`.
- Input: a `textEntry` field is open and focused; the window is hidden or switched away without a pointer press (agent focus, `OpenWindow` effect).
- Result: no paint, so no `None` record and no retire (retire only runs on window close). `canvas_text_key` consumes every key, Tab and shortcuts included, until a primary press lands outside the field's old box. Escape only sends `canvasEscape`; the field stays.
- Confidence: medium.

### 8. A hidden window leaves its gesture bar box and "Add to selection" behind
- `S/🔲️windows/🧱️chrome-paint-and-navbar/🦀️.rs:326` and `:341`.
- Input: show the bar by touch, switch that window to another tab (or maximise another window).
- Result: the painter no longer visits the window, so `bars[window]` and `adds` remain. Mouse or touch input inside the stale box no longer updates the last-touch state (a mouse click there does not hide other bars), and "Add to selection" is still on when the tab returns until the bar is repainted hidden.
- Confidence: high for the state; low impact.

## Checked and found fine

- Escape, Backspace, Delete, Tab, Shift+Tab decisions (`resolve_gesture_key`) match React's `resolveGestureKeyV1`; the engagement rung running first matches React's order.
- Text fields, dialogs, menus, palettes, cards, capture, dock drag and tour keep their keys in `gesture_key_route`; panel fields keep Backspace/Delete/Escape while a gesture runs.
- Window addressing for gesture keys (entry window, focused surface, hovered, focused, any).
- Space tap: remember on first down, ignore repeat, forget on pointer down and window blur, fire on release; text fields unaffected.
- 2D held press: released on lift, dropped on cancel and second finger, double tap only for touch, no duplicate mouse double-click path; camera held and released per pointer, also on window retire.
- 3D claimed touch: press sent once, cancel on second finger and pointer cancel, unsent press forgotten; camera intents strip the injected Shift.
- "Add to selection" Shift injection is limited to touch over a scene of that window; presses on the bar go to chrome (pane overlay hits are registered above the canvas).
- 3D right-click: the direct context pick and the queued non-primary pick do not select twice; empty space and selected elements keep the selection; a running gesture picks nothing.
- Chrome painter: new phase 15 and the step-strip tail of phase 9 terminate, including hidden bar, too-small window, glyph fault and missing window; cursor fields are reset.
- Hidden panels: held on skip, fetched once shown, both in the direct and the detached refresh; no permanently unfetched panel found apart from a failed render (as before).
- Last picture: previous documents retired after the successor is inserted, once; spawned document kept only for the same plugin and instance.
- OpenWindow: one window for two requests, seed addressed with `windowId`, journal token released on refusal.
- Import notices: success notice shown after mount; a refusal's worded reason reaches the open band (beside the generic toast).
- Compile: spot checks of new imports, crate dependencies, root re-exports, new struct fields and their initialisers, and the main borrow patterns showed no error. This is not a compile.

## Not covered

Test files were not reviewed. `⏱️camera` tests, the accessibility projection changes and the natural-source paging loop were only read briefly. The wasm build paths were not traced.
