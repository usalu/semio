# Package G: armed utility options in the Utilities rail (row 21)

Nothing was compiled, built or run. Paths relative to C; S and R as in `brief.md`; T = `R/🎯️targets/🧊️wgpu`, E = `R`.

## Changes per file
- `S/🔲️windows/⚓️dock-model-and-measures`: the measures projection is now shared. New `window_utility_options_records` (the `utility_options` half, root scrolls) and `publish_window_utility_options`; `refresh_window_measures` publishes and retires the second document beside the first. A partition overflow is the same named `Err`, pushed as a surface fault.
- `S/🔲️windows/🧱️chrome-paint-and-navbar`: pure `utility_rail_shows_options`, `utility_options_rect`.
- `S/🎚️chrome-state/⚓️dock-model-and-measures`: `WINDOW_UTILITY_OPTIONS_BODY_KEY`, `window_utility_options_surface_id`; `window_pane_owner` knows the surface (so actions carry the window's `windowId`). `S/🎚️chrome-state/🖱️pointer-input`: sibling focus clearing includes it.
- `S/🍱️view-chrome/⚓️dock-model-and-measures`: `paint_window_utility_options_step`; it and the Measures overlay now use one `paint_window_document_overlay_step`. Upward flow (React `direction="up"`), whole box registered as scroll region. A rail that shows none releases content focus.
- `S/🍱️view-chrome/🧱️chrome-paint-and-navbar`: `utilities_chip_right` extracted and reused.
- `S/🪀️view-panels/🖼️chrome-frame-and-main-window`: walk phase 16 between utilities (10) and projection (11).
- `S/📄️docs/🧬️component`, `S/🐙️state/🧩️session-and-topology`, `S/🪝️window-actions/🧩️session-and-topology` (fault `visited`), `T/🧰️fixtures/🐚️shell` (retirement): `window_utility_options_documents`.
- Re-export lines: `T/🔲️shell-windows`, `T/🍱️shell-view-chrome`, `T/🪝️shell-window-actions`.
- Keyboard. `S/🚶️session/🖱️pointer-input`: `retained_field_focus`, `retained_control_owns_keyboard`. `S/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard`: an unmodified key other than Escape goes straight to a focused value field (before app shell hooks, command chords, canvas keys, tool shortcuts), and `handle_engagement_key` treats it as `Typing`. This also fixes the same fault for Measures overlay fields: retained inputs do not set `input.focused_id`, so `content_is_editing` never saw them and digits could land on the entry line.
- `entry_line_window` needs no change: its retained branch accepts only the search surface.

## Decisions
- React is the reference: no heading above the options (the scoped group's own label is dropped), nested groups stay tree rows (closed unless `defaultOpen`), labels come unchanged from the app. First authored row lies lowest. "After the tool buttons" is above them on screen.
- Width = the theme's measures width, starting where the rail's buttons start, clamped into the window. Height = content up to the chip row at the top, then scrolls.
- Mobile: nothing extra; `reveal_utility_rail` already does not unfold there, and an unfolded rail shows the options.
- The engine surface is not closed on tool change or window close, exactly as the Measures overlay; only leases are retired.

## Integration requests
None open (`retained_control_owns_keyboard` is applied). No change needed for Space release: interaction-state already clears the pan flag first on `Space(false)`, and a press answered by a control records no tap and sets no flag.

## Tests (not run)
- Fixture `E/🧪️tests/🧫️fixtures/🎛️utility-options-rail/🔣️.json` (new; none existed on the TypeScript side). No TypeScript test reads it yet, and nothing is validated against a third-party library.
- `E/🧱️elements/🐚️Shell/🧪️tests/🎛️wgpu-utility-options-rail/🦀️.rs`, package `semio-renderer-wgpu-shell-tests-windows-2`, mounted in `T/🌆️shell-tests-windows-2/🦀️.rs`: split and overflow; visibility and placement; arm, reveal, press "Create Wall type" (addressed action), press the height field, republish (focus kept), type, put down.

## Review 2, findings 6 to 9 (all confirmed by reading)
- 6: `ui_event_from_key_action` gave nothing for Space on a toggle or button. The keyboard ladder now sends a focused control `KeyDown " "` (no repeats) and a field `TextInput " "`, before app hooks and chords.
- 7: a focused non-field control is `EngagementKeySurface::Control`. Digits still reach the entry line from a Control surface (the shared key table's rule).
- 8: `retained_context_menu_window` takes the topmost presented body in registration order first, so any floating box (options, Measures, pane bodies, panels) owns its points. A press on a gap opens the shell's "window" menu, not the canvas menu. Its other callers (canvas keys, fit, suggestions, gesture hover) now see the box too.
- 9: function keys and the context menu key (so Shift+F10) are no longer taken by a focused field.
- Open question, height: `LayoutNodeKind::Tree` ignores the authored `Scroll` spec in layout, so `retained_content_height` is the tree's own content height. The box hugs it.
- Open question, up-flow: it starts at its lowest rows (offset 0), but the rows above could not be reached: they lie at negative y and scrolling clamped to 0. Fixed in the engine (`🖱️ui/🎯️targets/🧊️wgpu/⚡️events`): new `block_reach`, so wheel, thumb, track press and scrollbar accept offsets down to the topmost child. Down-flow hosts are unchanged.
- Shell test extended: secondary press on the box, Space on the checkbox, low window with a wheel. Fixture gained `lowWindow`.

## Unsure
Compile: borrows and signatures checked by reading only.
Behaviour the shell test would show first:
- Engine up-flow really puts the first row lowest inside a TreeSection.
- Row heights: the low-window case assumes a 110 px window shows the lowest option and not the fourth.
- A pointer press on a checkbox gives it visible focus, and `dispatch_ui_event` routes `Scroll`.
- Press on the number field gives visible focus; `End` + Backspace clears it.
- A select near the window bottom opens its list on screen (not tested).
- "Keeps an open select across refresh" rests on key-based reconcile; only the caret case is tested.

## Not done
- React's selection-utility options row (`renderSelectionOptions`) and React's pane exclusivity on narrow or mobile windows.
- No check against the gesture bar or status pills overlapping a tall options box.
- No live run with the BIM plugin, no accessibility reader, no touch device.
