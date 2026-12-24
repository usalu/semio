# Package D: text edited in place (wgpu)

Nothing was compiled or run (brief). `rustfmt --check` parses the four text-field files. `C` = `/Users/ueli/.frz-native/tree`, `R` as in the brief, `F` = `R/🎯️targets/🧊️wgpu/🎭️scene-state/🔤️text-field`.

## Record key and shape (final, decided by the parent 2026-12-22 about 15:00)
`textEntry` on a meta layer is BIM's `{x, y, text, multiline, name}`; `textEdit` is the peers' `TextOverlay` only. Both keys are read in `F/📖️record/🦀️.rs` (`canvas_text_record(text_edit, text_entry)`), and `CanvasLayer` carries one field per key. An overlay wins when both are published.

## Changes
- `F/🦀️.rs`: the host holds an enum over overlay session and entry-line edit. `canvas_text_sync` takes `window_id`. New `canvas_text_paint` (box, selection, text, composition, caret) and `canvas_text_retire`. `CanvasTextAccessibility` has `multiline` and `focused`.
- `F/📌️edit/🦀️.rs` (new): pure `canvas_text_edit_placement` and `canvas_text_edit_scale`; line layout.
- `F/📖️record/🦀️.rs` (new): see above.
- `N/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`: only `sync_text_overlay`. New signature `(scene, layers, viewport, inner, ctx)`. It now takes the first meta record that HAS `textEdit` (before: only the first meta record was looked at, so BIM's separate `meta:text-edit` record was never seen).

## Decisions
- Font measure is in reach: `FontAtlas::pen_advance` and `measure_text`, the same advances `draw_text_on` pens with. Caret stops, selection, hit test and IME cursor rectangle come from them. The layout is redone at every paint; between a key and that paint Home, End, Up and Down use the previous stops.
- Box: 14 px text, 20 px line, padding 8/4, 1 px border, at least 8 columns, all times the scale; lines centred. Colours `background`, `border_normal`, `text`; selection `diagram_accent` at 0.35, as the overlay.
- As React: Enter submits unless Shift on a multiline text (single-line Shift+Enter submits). Escape sends `canvasEscape` and the field stays until the record goes. Reopens only on changed name or text.
- A primary press beside the field takes its keyboard away (React: focus moves to the drawing); a press on it gives it back. Middle and right presses always go to the drawing. The wheel was never intercepted.
- Preedit never sends `engagementInput`; commit does.
- A second canvas publishing the same name and text does not take the field over (would otherwise reopen every frame).

## Integration requests
1. REQUIRED to compile. `R/🎯️targets/🧊️wgpu/🏛️host-base/👕️canvas-surfaces/🦀️.rs`, after `record_canvas_surface`:
```rust
/// 🪟️ The window a painted canvas-2d surface belongs to.
pub fn canvas_surface_window(host_id: &str) -> Option<String> {
    SURFACES.with(|cell| cell.borrow().get(host_id).map(|surface| surface.window_id.clone()))
}
```
2. REQUIRED to compile. `N/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`, `render_canvas_2d` (line 300): replace `sync_text_overlay(&scene.controller_id, &scene.surface_id, &layers, &viewport, inner, ctx);` with `sync_text_overlay(scene, &layers, &viewport, inner, ctx);`
3. REQUIRED for the BIM field to be visible and clickable. Same file, at the end of `render_canvas_2d`, after the last `order.close(ctx.draw);` (line 470):
```rust
    semio_renderer_wgpu_scene_state::canvas_text_paint(&scene.surface_id, ctx.draw, ctx.atlas, ctx.theme, semio_renderer_wgpu_scene_state::canvas_text_clock_ms());
```
4. Accessibility. `R/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection/🔤️canvas-text-accessibility/🦀️.rs`: `focused: true,` -> `focused: field.focused,` and `multiline: true,` -> `multiline: field.multiline,`. `name` already arrives as the node's `label` (`Some(field.label)`), role `textbox`, value as `value_text`.
5. Closing window. `N/⌨️scene-input/🦀️.rs`, first line of `retire_canvas_window_step`: `semio_renderer_wgpu_scene_state::canvas_text_retire(window_id);` (a closed window publishes no record, so the field would keep the keyboard).

The two new files must be carried along with the tree (e.g. into `frozen-build.files` if that lists sources).

## Tests
Package `semio-renderer-wgpu-scene-state` (`F/🧪️tests/🦀️.rs`, mounted by `F/🦀️.rs`):
- `canvas_text_edit_placement_follows_the_shared_fixture` (reads `🔤️text-edit.json`)
- `canvas_text_records_are_told_apart_by_shape`
- `canvas_text_edit_speaks_the_entry_line_from_open_to_removal` (open, type, Shift+Enter, Enter, Escape, republish, removal)
- `canvas_text_edit_of_one_line_takes_no_line_break_and_no_preedit`
- `canvas_text_edit_leaves_the_pointer_to_the_drawing_and_keeps_the_keyboard_off_screen`
- The two existing tests pass the new `window_id`.
No third-party comparison natively; the fixture's positions are checked against three.js by the TypeScript test.

## Unsure
- Borrow and type checks by reading only. The glyph baseline `(line + 0.7 size) / 2` and the draw order of box and glyphs under the pushed scissor are not seen on screen.
- Assumes a key or IME event causes a canvas repaint (the overlay path relies on the same for its caret).

## Not done
- Touch long press on the canvas is off while any field is open (`canvas_touch` in interaction-state asks `canvas_text_active`), also beside the BIM field.
- The snapshot canvas path returns before the text sync (as before): a canvas published as snapshot pages opens no field.
- No horizontal scrolling; the box grows with the text.
