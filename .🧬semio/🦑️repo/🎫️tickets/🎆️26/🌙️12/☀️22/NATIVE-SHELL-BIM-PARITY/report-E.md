# Package E: step strip, announcements, rail unfolding, gesture bar (rows 7 and 10)

Nothing was compiled or run. Paths are relative to C. S and R as in `brief.md`; T = `R/🎯️targets/🧊️wgpu`.
**C does not compile until requests 1 to 3 below are applied.**

## Changes per file
- new `S/🍱️view-chrome/🎛️gesture-bar/🦀️.rs` (+ `🧪️tests/🦀️.rs`): command selection, visibility, placement (all pure), `toolbar` grouping, retained paint of one key per opportunity, actions per key.
- new `S/🍱️view-chrome/🪜️step-strip/🦀️.rs` (+ tests): step and check-result rows (pure), strip box and painter.
- `S/🔲️windows/🧱️chrome-paint-and-navbar/🦀️.rs` (+ `🧪️tests/🦀️.rs`): gesture touch state (last touch, bar boxes, "Add to selection" per window) and the rail reveal rule.
- `S/🗨️view-overlays/🧱️chrome-paint-and-navbar/🦀️.rs` — this is the window-chrome painter of the top chips (`paint_window_pane_chips_step`): reveals the rail on its first opportunity, paints the step strip after the unsaved marker.
- `S/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs`: answers `framework.gestureBar` (the Add toggle) itself.
- `S/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs`: per window two polite status nodes `shell.tool-step.<window>` and `shell.check-result.<window>` (empty when there is nothing, so the region exists before its text changes); gesture bar keys grouped under a `toolbar` node.
- `T/📖️shell-vocab/🔎️window-sync-and-search-vocab/🦀️.rs` and `🧪️tests/🦀️.rs`: `ui.host.gestureBar/gestureAdd/gestureClear`, EN and DE.

## Decisions
- Bar state lives in `shell-windows` (thread_local, as the shell announcement does) because `shell-actions` sits below `shell-view-chrome` and must flip the toggle. The bar keeps its own "last pointer was a finger": `shell_hooks.note_touch(false)` also fires on keys, React's bar does not.
- Keys register as `HitKind::Button` with an `event`: a `Toggle` hit returns before dispatching it. The `shell.` id prefix gives chrome the pointer.
- The rail follows React: it keys on the armed **utility** whose window measures carry utility options, not on `SET_ACTIVE_TOOL`. So dispatch-action needs nothing for it (the brief and audit pointed there). The hook sits where measures are published, which covers click, key and guest request.
- `window-actions-and-commands` is unchanged: native status rows are not live, so progress is already outside any live node.
- Bar labels are the action's own `label.resolve`, as the native Actions pane (React also applies an app label overlay).

## Integration requests

1. Crate root `T/🍱️shell-view-chrome/🦀️.rs`, after the `staged_view_chrome__storage_prefs_and_i18n` lines:
```rust
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🎛️gesture-bar/🦀️.rs"]
mod staged_view_chrome__gesture_bar;
pub use staged_view_chrome__gesture_bar::*;
#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🪜️step-strip/🦀️.rs"]
mod staged_view_chrome__step_strip;
pub use staged_view_chrome__step_strip::*;
```

2. `S/🔲️windows/🧬️component/🦀️.rs`, after `pub utility_bar_folded: HashMap<String, bool>,`:
```rust
    /// 🗂️ Per window the armed utility whose published measures carry its options.
    pub utility_rail_options: HashMap<String, String>,
    /// 🪟️ Per window the utility the rail was last revealed for.
    pub utility_rail_revealed: HashMap<String, String>,
```

3. `S/🐙️state/🧩️session-and-topology/🦀️.rs`, after `utility_bar_folded: HashMap::new(),`:
```rust
                utility_rail_options: HashMap::new(),
                utility_rail_revealed: HashMap::new(),
```

4. `S/🔲️windows/⚓️dock-model-and-measures/🦀️.rs`, `refresh_window_measures`, in the window loop directly after the `if !windows.contains(&window_id) { continue; }` block (without it the rail never unfolds):
```rust
            self.note_utility_rail_options(&window_id, measures.get(&window_id).map_or(&[], Vec::as_slice));
```

5. `S/🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs` (without it the bar is never painted). In arm `13 =>` replace
```rust
                cursor.item += 1;
                cursor.phase = 3;
```
with
```rust
                cursor.group_phase = 0;
                cursor.rect = None;
                cursor.depth = 0;
                cursor.phase = 15;
```
and add before the `5 => {` arm:
```rust
            15 => {
                let Some((window_id, window_rect)) = self.dock.dock_window_plan.get(cursor.item).cloned() else {
                    cursor.phase = 5;
                    return false;
                };
                let gesture = self.as_session().gesture_flags_of_window(&window_id);
                if !self.as_chrome_view().paint_window_gesture_bar_step(cursor, draw, atlas, icons, input, theme, &window_id, window_rect, gesture) {
                    return false;
                }
                cursor.scalar = 0;
                cursor.item += 1;
                cursor.phase = 3;
            }
```
`gesture_flags_of_window(window_id) -> (bool, bool)` is package A's; it was not in C when I finished. Adjust the receiver to where A put it.

6. `T/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (the file with `handle_pointer_button`), as the first statements of **both** `handle_pointer_button` and `handle_pointer_move`:
```rust
        semio_renderer_wgpu_shell_view_chrome::note_gesture_pointer(pointer.kind == ui_render::PointerKind::Touch, x, y);
        let mut modifiers = modifiers;
        modifiers.shift |= pointer.kind == ui_render::PointerKind::Touch && self.shell.input.scene_pointer_target_at(x, y, &self.input, &self.theme).is_some_and(|target| semio_renderer_wgpu_shell_view_chrome::touch_adds_to_selection(&target.window_id));
```

7. Optional, `S/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs` next to `self.windows.utility_bar_folded.remove(&window_id);`: `semio_renderer_wgpu_shell_windows::note_gesture_bar(&window_id, None);` (a closed window's bar box otherwise stays and swallows touch notes in that area). (`shell-session` already depends on `shell-windows`.)

8. Optional, `T/♿️accessibility-mirror/🟦️.ts`: the mirror gives status nodes only `aria-label`; screen readers announce changes of a live region's text. Add `|| node.role === "status"` to the `textContent` condition. This affects every existing polite node; not verified with a reader.

## Tests (not run)
- `semio-renderer-wgpu-shell-view-chrome`: gesture-bar (`🗝️commands.json`; visibility rows of the React bar test; placement; pointer and toggle state) and step-strip (`🪜️tool-step/🔣️.json`; result against progress). Mounted by `mod tests` in each module, so they need request 1.
- `semio-renderer-wgpu-shell-windows`: rail reveal sequence of the React `Window` test (no JSON fixture exists).
- `semio-renderer-wgpu-shell-vocab`: the three labels equal the texts in `content-hosts/🟦️.ts`.

## Unsure it compiles
Borrows and types were checked by reading only. Most likely trouble: `group_gesture_toolbars` closure lifetime inference in view-panels; `resolve_window_actions` item type in the gesture module; `ActiveSession.app` field access. Existing tests that assert the complete chrome accessibility node list will see the new status nodes.

## Not done
- **wgpu paints no utility options at all** (`partition.utility_options` has no consumer in the shell), so the unfolded rail shows the utility buttons only. The unfolding is as React's, its content is not. This needs its own package.
- "Selected" is: select utility (or none) and any interaction domain has a selected id. It is not per window, and a scene without an interaction domain never offers add/clear. React's `worldPick` clear for that case is missing.
- Bar and strip have no paint or hit test with a real `ShellState`; no touch device.
