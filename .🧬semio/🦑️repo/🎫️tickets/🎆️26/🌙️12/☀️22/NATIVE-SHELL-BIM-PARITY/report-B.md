# Package B: context pick, 2D camera commit, 2D touch, local hover

Nothing compiled or run. Paths: R, N, S, C as in `brief.md`.

## State found in C
Before this package started, C already held part of row 3 (file times 14:37; the live tree does not have it): `S/🕹️input/⌨️keyboard-and-palette` (`canvas_gesture_takes_secondary`, `canvas_context_press`), `open_context_menu`, `N/🎨️scene-render-entry` (`canvas_context_press`), the secondary-press gate in `N/⌨️scene-input` and a unit test. `canvas_secondary_press_reaches_the_app`, `app_picks`, `gesture_takes_secondary` and `surface_canvas_context_press` did not exist, so C did not compile. Someone else may be working on row 3; merge with care.

## Changes per file
- `N/🖌️canvas2d/🎯️context-target`: `app_picks`, `gesture_takes_secondary`, `canvas_secondary_press_reaches_the_app`, all flags read over all meta records; `canvas_hover_outline` (screen polylines of a circle, line or path).
- `N/⌨️scene-input`: a finger press is held until more than 8 px or lift; a second finger, long press or cancel drops it with no action; travelled press sends down (landing) and move together; two taps within 350 ms and 24 px send `canvasDoubleClick`; pending cameras are flushed before every canvas pointer action; a gesture holds its camera until release; local hover writes `SceneSurfaceState::hovered_control_id`; keyboard cursor reads flags over all meta records; re-exports `flush_scene_cameras`, `hold_scene_camera`, `release_scene_camera`.
- `N/📷️scene-camera-dispatch`: a bounded (256) owed-camera ledger over the credit store; `pub fn flush_scene_cameras(input: &mut InputState<ActionDescriptor>) -> bool`; the cursor emits only what the ledger still owes.
- `R/🎞️Scenes/⏱️camera`: pure `CameraCommit` schedule, `CAMERA_COMMIT_QUIET_MS`.
- `N/🗃️scene-state/🖱️canvas-gestures…`: `CanvasGesture::held_press`; `canvas_wants_hover` and `canvas_active_utility` over all meta records.
- `S/…/🔁️deferred-menus`, `S/🕹️input`: not edited by me (already done, see above).

## Decisions
- `flush_scene_cameras` takes the input queue: without it the `setCamera` cannot be ordered ahead of the next action.
- Row "no declaration: a right press stays canvas input and the menu picks nothing" of `🖱️context-pick.json` is skipped by name: the present rule (`secondaryPresses: true`, or `secondaryGesture` with `gesture`) is kept. The fixture contradicts it.
- As React's schedule, a camera sent by the quiet timer is sent once more ahead of the next press or key.
- The long press stays where it is (`👆️text-touch`, 500 ms, 10 px). `touch-session` constants untouched.

## Integration requests
1. Required to compile. `R/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs`, after `surface_canvas_context_target`:
```rust
/// 🫳️ The context press the canvas2d surface under a WINDOW-LOCAL point sends before its menu opens.
pub fn surface_canvas_context_press(window_id: &str, x: f32, y: f32) -> Option<ActionDescriptor> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let hit = engine.scene_at(window_id, x, y)?;
        let tree = engine.tree(window_id)?;
        let UiNode::ComponentScene(scene) = &tree.node(hit.node)?.spec.0 else { return None };
        semio_renderer_wgpu_scene_render::canvas_context_press(scene, hit.rect, x, y)
    })
}
```
2. `🎮️interaction-state/🦀️.rs`, `handle_pointer_button`, after `self.input.pointer_down = down;` (press anywhere):
```rust
        if down {
            semio_renderer_wgpu_scene_state::flush_scene_cameras(&mut self.input);
        }
```
3. Same file, `DispatchEvent::KeyDown` arm, before `if let Some(action) = key_action_from_dispatch(key, true)`:
```rust
            if !*repeat {
                semio_renderer_wgpu_scene_state::flush_scene_cameras(&mut app.input);
            }
```
4. Painter, `N/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` (not mine; edited by someone at 14:53), in `render_canvas_2d` directly before `let typing = …canvas_text_over(…)`:
```rust
    if let Some(hovered) = local.hovered_control_id.as_deref().filter(|_| inner.contains(ctx.input.pointer_x, ctx.input.pointer_y)) {
        for polyline in super::context_target::canvas_hover_outline(canvas, hovered, &camera) {
            for pair in polyline.windows(2) {
                ctx.draw.push_line(pair[0][0] as f32, pair[0][1] as f32, pair[1][0] as f32, pair[1][1] as f32, CANVAS2D_SELECTION_GLOW, 3.0);
            }
        }
        order.vector();
    }
```
Until then the hover id is stored but not drawn, and `canvas_hover_outline` warns as unused.
5. Package C: the 3D camera can use `semio_renderer_camera::CameraCommit`.

No `mod` or crate-root lines are needed.

## Tests and packages
| Fixture | Test | Cargo package |
|---|---|---|
| `🖱️context-pick.json` (8 of 9 rows) | `context-target/🧪️tests/🔬️unit` | `semio-renderer-wgpu-scene-canvas2d` |
| `🎥️camera-commit.json` | `🔬️wgpu-canvas2d` | `semio-renderer-wgpu-scene-ink-tests` |
| `👆️touch.json` | `🔬️wgpu-canvas2d` | `semio-renderer-wgpu-scene-ink-tests` |
| context press action | `🔬️wgpu-surface-context-menu` | `semio-renderer-wgpu-scene-render` |

Also added: camera order and hold, local hover, outline, flags over all meta records. The touch test stands in for the shell's long press itself (cancel all, then menu). Adjusted: pan cases take the `setCamera` of the release from the queue and give the right-button case `secondaryPresses: true` (it could not pass under the present rule); the two-finger test now expects `setCamera` before the next press.

## Unsure about compiling
- `SceneCell` static inside the camera-dispatch module (visibility from a child module, `Send` of the ledger).
- Borrows in `canvas_held_press_move` / `canvas_held_press_release` around the action batch.
- Lock order: `flush_scene_cameras` takes the scene-state and UI locks one at a time and deliberately does not call `component_scene_is_presented` (the render step may hold the engine mutably).

## Not done / not checked
- Ctrl+click as a context click: not traced in the shell.
- Nothing wakes an idle app for the 120 ms camera deadline; the cursor still runs only when a frame runs (as before). Not checked whether a wheel burst is followed by such a frame.
- `sync_text_overlay` (package D) and the gumball meta still read only the first meta record.
- Shell tests outside my files were not re-read one by one; any that expects an exact action list right after moving the camera will now see `setCamera` first.
