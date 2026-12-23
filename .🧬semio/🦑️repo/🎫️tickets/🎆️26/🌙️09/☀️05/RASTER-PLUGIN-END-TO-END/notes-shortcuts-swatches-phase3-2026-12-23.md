# Shortcuts, swatches and layer rename (phase 3, 2026-12-23)

X = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `X/✏️editor`. Nothing was compiled or run with cargo.

## Shortcuts
| Keys | Action |
|---|---|
| `o` | ellipse select tool |
| `shift+]` / `shift+[` | brush hardness up / down (tenth grid) |
| `d` | default colors |
| `mod+=` / `mod+-` | zoom in / out (step 1.25, 0.05 to 32) |
| `shift+0` | actual size |
| `mod+0`, `shift+1` | fit to window |
| Space held | pan while dragging |

The seven commands are declared from one table, `RASTER_VIEW_COMMANDS` in `E/🎮️commands/🔭️view/📇️contracts/🦀️.rs`; app assembly folds over it and `shortcuts.test.ts` reads it.

Hold-space: no new action or keybinding. Canvas2d surfaces already panned with held Space; the Paint2d surface (React `🖌️Paint2dHost`, wgpu `⚙️EngineCanvas/…/🖌️paint2d`) now does the same through the existing mechanism (`canvasSpaceHeldV1`, `canvas_space_held`). The React change also lets a middle-button pan work while a selection tool is active. No hand cursor is shown while Space is held.

## Crate
`semio-s-artifact-raster-raster-editor-view` (`E/🎮️commands/🔭️view`): hardness, default colors, zoom, the retained tool-id and publication-lane tables, and the eight small command files moved out of `editor-commands`.

## Colors
- Config field `recent_colors` (space separated, newest first, at most 8, persisted local-only), mutation `SetRecentColors`, schema leaves updated.
- Recorded by `setBrushColor`, `setSecondaryColor`, default colors, brush strokes, fill region and fill selection (not for masks or the eraser). `paintStroke`, `fillRegion`, `fillSelection` declare the Config lane.
- Inspector (`E/📌️panels/🔍️inspection/🎨️colors`): foreground, background, swap, default colors, 8 fixed swatches, recent swatches. Swatch inputs bind Change (wgpu) and Commit (React).

## Layer rename
The layer tree rows rename in place and dispatch `patchLayer` with field `name` (undoable).

## Tests
- Passed with Bun: view, shortcuts, inspector colors, rename, recent colors (8 tests, 83 expects together); config `🟦️.ts` 22 pass.
- Written, never run: all Rust tests; `🖌️Paint2dHost/🧪️tests/✋️space-pan/🟦️.tsx` (needs the repo vitest runner: it refuses to start without an explicit vitest policy, and `bun test` lacks `vi.hoisted`). It is also not registered in the React package's `📜️script.ts`.
- No test covers the wgpu space pan.

## Open
- The wire law expects `bounded_first_step_tool_proofs().len() == 51`; it was not recomputed. Its retained counts read 56 while the table has 60 ids after the geometry session's rows, and `🖥️app` did not yet list `addGuide`, `moveGuide`, `removeGuide`, `setViewAid`, `clearGuides` when last read (geometry session's work in progress).
- Test-source budgets over: editor root (36 files, 291,069 bytes), `editor-commands` (268,598 bytes). Editor root lib is 261,296 of 262,144 bytes.
