# 🔭️ View and artboard in the draw editor

## ⚠️ Verification

**Nothing has run successfully. All tests are written, not run; no Rust has been compiled.**

| Check | Result |
| --- | --- |
| `repo test-file` on the view geometry test (local, twice) | exit 75, tooling snapshot not promotable; nothing ran |
| `repo test-file` on the guides test (local) | exit 75; nothing ran |
| `repo cargo … check` of editor and viewer with `--tests` | refused, `stale-binary-contract` |
| fleet `test-file` on the guides test | refused, `no-cut` (reported as blocker) |

No further local runs since the coordinator's test hold.

## What a user can now do

| Action | How |
| --- | --- |
| Zoom in, zoom out (about the view centre), zoom to 100 % | `mod+=`, `mod+-`, `mod+0`, palette; editor and viewer |
| Fit drawing | `mod+1`, palette |
| Fit selection | `mod+2`, palette (no selection: nothing happens) |
| Fit artboard | palette only: six commands, five chords |
| Grid on/off and spacing | canvas window options, "Guides" group |
| Rulers on/off (top and left) | canvas window options, "Guides" group |
| Artboard width and height | properties panel with nothing selected, one undo step each |
| Fit artboard to drawing | same panel and palette, one undo step; moves all layers to the origin, refused while a layer is locked and a move is needed |

Camera, grid and rulers are persisted local window configuration. Artboard edits are document mutations (`set-artboard`, plus `drag-layers` when the artwork moves); no new mutation was needed.

## 🧲️ Snapping hand-off

`DrawingCanvasWindowConfig::snap_grid_spacing() -> Option<f64>` returns the authored `grid_spacing` (default 10, range 1 to 100000) while `snap_to_grid` is on, else `None`. The snapping owner's `🧲️snapping/🦀️.rs` already calls it. The grid can be coarser on screen than the authored spacing when zoomed out; snapping uses the authored spacing.

## Files

Under `🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any` of the draw plugin:

- `🧬️schema/🧮️geometry/🔭️view/` (new: Rust, TS twin, tests), fixture `🧪️tests/🧫️fixtures/🧮️geometry/🔭️view/🔣️.json`
- `✏️editor/🎮️commands/🔭️view-window/`, `✏️editor/🎮️commands/🖼️artboard/` (new, each with tests and a neutral fixture)
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/☑️options/📏️guides/` (new), canvas `🦀️.rs` (meta record, framing), `🎚️config/` (Rust, JSON schema, TS, proto, GraphQL, fixture, tests)
- `✏️editor/` dispatch table, bounded commands, proof catalog, args bridge, manifest, terminology, play app, properties panel, command-law list
- `👁️viewer/` (zoom commands, keybindings, tests)

Framework, `🧱️elements/📐️Canvas2dHost/`: `📏️guides/` (new, with fixture and test), `🗂️layers-session/🟦️.ts`, `🖍️layer-paint/🟦️.ts`.

## Not done

- Grid and rulers are drawn only by the web `Canvas2d` host; the wgpu canvas does not read the meta `grid` / `rulers` fields.
- Rulers have no pointer position marker and no draggable guides.
- No test asserts the new framing and `meta` records of the canvas scene.
- The artboard fit ignores stroke width, as the existing layer bounds do.
- Not seen in a running app.
