# ⌨️ BIM keyboard cursor in `~/.frz/ccx` (2026-12-24)

Nothing was compiled or run.

## Not lost, so not restored
The nine `cursor*` commands, `🎮️commands/🧭️cursor-keys` and `run_cursor` were removed on purpose by the features line and replaced by the host's keyboard cursor:
- `keyboard-cursor-1223.md` §1: delete the `mod+arrow` cursor (second path, does not snap).
- `built-1223-keyboard.md` "Removed"; `conflicts-editor.md`: the removal stays; `live-convergence-1223.md`: absent "(intended)".

Present in ccx, checked by reading: `🧵️gestures/⌨️cursor` (+ unit test on `⌨️keyboard-cursor`), `keyboard_cursor_record` (kit), the record on plan, section and sheet (`🖥️play-app`), React `📐️Canvas2dHost/🎯️keyboard-cursor` reading `step`, `space`, `escape`, `targets`, `announcement`, wgpu twin in `⌨️scene-input`.
The cursor presses through the pointer lane, so every tool that takes a canvas click takes it; no per-tool wiring is needed. Restoring the old commands would add a second, non-snapping path and `mod+arrow` collisions.

## Fixed (`cursor-restore-1224.patch`)
`surface_plan_describe`, `surface_section_describe`, `surface_sheet_describe` (EN/DE) still described Ctrl/Cmd+arrows and Ctrl/Cmd+Enter.

## Public items of bim-1223e absent in ccx
Method: name comparison of `pub` items, enum variants and command rows over all `.rs` of the BIM plugin (script, heuristic). No crate is named "chrome"; all directories were compared.
| Item | Verdict |
|---|---|
| 9 `cursor*` commands, `FINE_STEP`, `COARSE_STEP`, `Cursor`, `run_cursor`, `cursor_start`, owner `cursor`, `nudge`, `mod cursor_keys`, `cursor_point` | removed on purpose (above) |
| `REPORT_LINES` (natural-file) | moved: `🚪️io/📤️export/🗒️notes` `render` caps with `MAXIMUM_LINES` |
| outliner `branch` (reveal the selected row) | absent in ccx and live; deferred on purpose (`converge-1223e.md`: needs the framework half, `1223e/4-tree-window-revealed-after-underlays-1223e.patch`) |

## Open
- Compile and run; browser and screen-reader check of the cursor.
