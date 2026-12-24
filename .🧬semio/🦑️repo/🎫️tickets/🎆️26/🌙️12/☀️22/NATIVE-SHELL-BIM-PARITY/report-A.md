# 🗝️ Package A: gesture keys, entry line, Space tap, 3D zoom keys

Nothing was compiled or run. All paths are in `C = /Users/ueli/.frz-native/tree`.
`R` = `C/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `S` = `R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `KB` = `S/🖐️pointer/⌨️keyboard-and-palette`.

**The tree does not compile until requests 1 to 3 are applied and packages B and C have landed (request 4).**

## Changed

| File | Change |
|---|---|
| `KB/⌨️keyboard/🗝️gesture-keys/🦀️.rs` (new) | `resolve_gesture_key`, `GestureKeyState`, `GestureKeyDecision`, trait `EntrySteps` on `HashMap<String, u32>`, `canvas_gesture_flags` |
| `KB/⌨️keyboard/🗝️gesture-keys/🔌️host/🦀️.rs` (new) | `gesture_key_route` (collect and decide), `handle_gesture_key`, `disarm_on_escape`, `remember_space_tap`, `forget_space_tap`, `release_space_tap`, `flush_pending_cameras`, `request_world_fit`, `entry_line_window` |
| `KB/⌨️keyboard/🗝️gesture-keys/🧪️tests/🦀️.rs` (new) | fixture test, entry steps, canvas flags |
| `KB/⌨️keyboard/🗝️gesture-keys/🧪️ladder/🦀️.rs` (new) | five ladder laws |
| `KB/⌨️keyboard/🦀️.rs` | `mod` and re-export; camera flush at the top; `canvasEscape` when a canvas drag is cancelled; gesture rung after the engagement step; engagement surface of the focused entry line; Shift+1/2 reaches 3D; idle disarm rung calls `disarm_on_escape` |
| `KB/🦀️.rs` | re-exports |

## Decisions

- **Gesture rung after the engagement step, not before.** In React the engagement keys run first: `🪟️Window/🟦️.tsx` listens in the capture phase and stops propagation, so `handleAppKeydown` never sees a key the keyed tool takes. Both hosts use the same `engagement_key_command`.
- The one difference was the focused entry line. A retained-focused line has no `input.focused_id`, so native classed it as `Viewport`. It is now `Window` (empty) or `Typing`, as React's `engagementKeySurface` does. Without this, Escape and Backspace in the line never reached the gesture or the text field.
- **Drawing surface focus.** wgpu does not focus a `ComponentScene` on press. "Surface focused" therefore means: no text field, no chrome control, no retained control has focus, and the active window shows a 2D canvas or a 3D view. Shift+Tab still always leaves.
- **Key repeat follows TypeScript.** A repeated Space never arms or re-arms the tap; it does not cancel an armed one. The task text said "unless the key repeated", which TypeScript does not do.
- Escape disarms the **active** window's utility while the utility state is read from the target window, as `handleAppKeydown` does. An armed mode tool without a utility gets no `canvasEscape`, also as in TypeScript.
- Shift+1/2 order: 2D under pointer, 3D under pointer, 2D active window, 3D active window.

## Integration requests

### 1. State fields (owner of `shell-input` and `shell-state`)

`S/🕹️input/🧬️component/🦀️.rs`, in `ShellInputState` after `pub keybinding_capture_control_id: Option<String>,`:

```rust
    /// 👆️ The gesture action a held Space fires on release.
    pub space_tap: Option<ActionDescriptor>,
    /// 👣️ Values each window's typed entry line has stepped past.
    pub entry_steps: HashMap<String, u32>,
```

`S/🐙️state/🧩️session-and-topology/🦀️.rs`, after `keybinding_capture_control_id: None,`:

```rust
                space_tap: None,
                entry_steps: HashMap::new(),
```

### 2. 2D flags reader (ui-engine)

`R/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs`, above `fit_canvas_at`:

```rust
/// 🚩️ The meta records of every canvas2d scene window `window_id` presents; `None` when it presents none.
pub fn window_canvas_meta(window_id: &str) -> Option<Vec<serde_json::Value>> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let tree = engine.tree(window_id)?;
        let mut pending: Vec<_> = tree.root.into_iter().collect();
        let mut records = None;
        while let Some(id) = pending.pop() {
            pending.extend(tree.children(id));
            let Some(UiNode::ComponentScene(scene)) = tree.node(id).map(|node| &node.spec.0) else { continue };
            let Some(canvas) = scene.canvas_2d.as_ref() else { continue };
            records.get_or_insert_with(Vec::new).extend(semio_ui_retained_tree::canvas_content::canvas_meta_layers(canvas));
        }
        records
    })
}
```

### 3. Space and pointer (coordinator, `R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs`)

In `handle_key`, inside `if let KeyAction::Space(pressed) = &action`, after the `apply_focused_text_editor_key` block and before `self.space_pressed = *pressed;`:

```rust
            if *pressed {
                PointerCtx::of(&mut self.shell).remember_space_tap(&modifiers, &self.input);
            } else if let Err(err) = PointerCtx::of(&mut self.shell).release_space_tap().await {
                log_debug(&format!("keyboard failed: {err}"));
            }
```

In `handle_pointer_button`, after `self.pointer_down = down;`:

```rust
        if down {
            PointerCtx::of(&mut self.shell).forget_space_tap();
        }
```

Where the host handles window blur, call `forget_space_tap()` as well (React forgets the tap on blur).

### 4. From packages B and C

- B: `semio_renderer_wgpu_scene_render::flush_scene_cameras()`.
- C: `infinite_world::world::world3d_flush_camera(&mut World3dState)`, `world3d_request_fit(&mut World3dState, bool) -> bool`, fields `WorldSelectionState::engagement_gesture` and `engagement_cycle` (both `bool`).
- No crate edge is missing: `shell-pointer` already depends on `scene-render`, `ui-engine` and `semio-os-infinite`.
- To check: the flush runs before the key is answered. If C's flush only queues an intent in the world authority, the camera can still be published after the key's action.

### 5. Test mount (coordinator)

`R/🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/🦀️.rs`, beside the other mounts:

```rust
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🗝️gesture-keys/🧪️ladder/🦀️.rs"]
mod gesture_key_ladder_tests;
```

## Tests

- `semio-renderer-wgpu-shell-pointer`: fixture, entry steps and canvas flags. Already mounted by the module itself. The fixture is read in place from `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json` (path checked).
- `semio-renderer-wgpu-shell-tests-input-3`: the ladder laws, after request 5.

## Unsure it compiles

- The signatures from B and C are assumed from the task text.
- Closure lifetimes in `gesture_key_route` (`probe`, `declares`, `addressed`).

## Not done

- A press on a drawing surface does not keep the focus on the entry line: the retained router clears focus when a press lands on a node that cannot take it (`🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🖱️accessibility-and-pointer-dispatch/🦀️.rs`, `set_focus`/`clear_focus` on press).
- After Tab in the entry line the published value and `engagement_inputs` are cleared, and the accessibility text buffer is emptied. Whether the retained input node's own edit buffer empties is unverified; it needs a run.
- No ladder law for a 2D canvas: it needs a painted retained document.
- The live tree's copy of the keyboard file is newer (menu bar). The edits here are local hunks and need a three-way merge.
