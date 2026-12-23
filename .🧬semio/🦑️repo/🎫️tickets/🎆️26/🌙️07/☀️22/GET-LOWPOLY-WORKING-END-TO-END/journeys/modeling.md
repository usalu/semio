# Modeling and viewport journeys (`modeling.ts`)

State on 23 December: written and listed (`lowpoly-journeys.ts --list`, 21 journeys), never run against a server.

Paths: `E` = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `U` = `🧰️framework/🔨️modules/🖱️ui`.

Every journey loads the reference cube (side 2, corners ±1) with `loadMeshRequest` and `mode=replace`. Expected values are analytic: area, triangle count, bounds and camera pose of that cube. No third-party geometry library is used here.

| Journey | Asserts |
| --- | --- |
| `modal-{extrude,inset,bevel,subdivide}` | live preview, pixels, Escape restores model and selection, undo after Escape undoes the import (so no edit was written), confirm, undo, redo |
| `modal-loop-cut` | 4 then 12 preview segments on an unchanged mesh, 28 triangles after confirm |
| `modal-mirror` | symmetric about x = 0 after all vertices moved by 0.5 |
| `modal-extrude-drag` | value follows the held pointer, release keeps it, still click confirms |
| `typed-operation-value` | `0.5`, `1,5`, `-0.5` give area 28, 36, 20; status and slider follow |
| `typed-transforms`, `german-typed` | typed move, scale, rotate (German verbs and decimal comma in `de`) |
| `snap-operation`, `snap-gumball-{grid,shift}` | grid 0.25 and 0.3 |
| `axis-lock-typed` | `y 1 . 5` during a drag, readout text, Escape, Enter, move of exactly (0, 1.5, 0) |
| `view-standard`, `view-projection-list` | six standard views, orthographic, history leaves the view alone |
| `view-framing` | target and distance `radius / sin(fov/2) * 1.1` for one face and the scene |
| `view-shading` | five shading words and the edge toggle |
| `keyboard-only`, `keyboard-granularity` | Tab, arrows, `+`, selection, operation, history without a pointer (setup of the cube uses the pointer) |
| `german-modeling` | option labels, refusal notice, status, slider label |

## Relies on

| What | Source |
| --- | --- |
| Key bindings | `E/✏️editor/📋️manifest/🦀️.rs:231` (operations), `:253` (views), `:279` (grid snap) |
| `mode` argument of the import | `E/✏️editor/📋️manifest/🦀️.rs:168` |
| Operation ranges and defaults | `E/✏️editor/🧰️kit/🎛️operation/🦀️.rs:78` |
| Preview published as the scene; loop cut as lines | `E/✏️editor/🕹️play-app/👁️operation-preview/🦀️.rs:47` |
| Typed number and transform | `E/✏️editor/🎮️commands/💬️engagement/🦀️.rs:87` |
| Standard view axes, framing formula | `E/✏️editor/🧰️kit/🎥️framing/🦀️.rs:14`, `:58` |
| Keyboard camera (15°, factor 1.2) | `H/🌐️World3dHost/⌨️keyboard/🟦️.ts:32` |
| `data-selection-json`, camera attribute | `H/🌐️World3dHost/🟦️.tsx:179`, `🔗️instance-selection/🟦️.ts:424`, `🔭️scene-schema/🟦️.ts:475` |
| Readout words and format | `H/🌐️World3dHost/🔐️gumball-lock/🟦️.ts:84`, `💬️readout-line/🟦️.tsx:8` |
| Drag keys on `window` capture | `U/🧱️elements/🎬️Scene/🕹️gumball/🟦️.tsx:501` |
| Typed line and keyed tool routing | `U/🧱️elements/🪟️Window/🟦️.tsx:338`, `U/🔨️modules/⌨️engagement-keys/🟦️.ts:97` |
| Status rows, possibles toggle | `U/🧱️elements/🎮️Engagement/🟦️.tsx:315`, `U/🧱️elements/🔍️WindowSearch/🟦️.tsx:567` |
| Labels | `E/✏️editor/🗣️terminology/🦀️.rs`, `E/🧬️schema/⚠️faults/🦀️.rs`, read at load time |

## Expected to fail from source reading (inference, not run)

The window's keyed tool takes `keydown` on `document` capture and turns every bare or Alt-modified digit into typed text (`engagement-keys/🟦️.ts:97`, `matchesChord` is never reached). The manifest binds `1`–`4` and `alt+1/3/5/7`. If so, `view-standard` and `keyboard-granularity` fail. The journeys follow the manifest and are not worked around.

## Guessed

1. `data-meshes-json` carries the preview mesh, and `data-selection-json` carries `selectionMode`, `componentIds`, `shading`, `showEdges`, `gumballConfig` as read from source.
2. The command panel stages `loadMeshRequest`'s `mode` as a fillable control.
3. Triangle counts after extrude, inset (20), bevel (16), subdivide all faces (48, 192), loop cut (28); which half a bisect keeps does not matter.
4. Undo and redo cover document edits only, not camera, shading or selection; the selection is picked again after history.
5. Engagement option ids reach the DOM; the chips' `aria-label` is the PascalCased authored label.
6. The projection entry is found by its text in the typed line's suggestion list, and the line is unfolded by typing `0`.
7. A refused operation shows its fault text in `[data-semio-transient-notice]` without a console error.
8. The published camera has `projection.mode.kind`.
9. Alt and Shift chords produced by Playwright match the bindings (`Alt+Shift+1`, `Alt+z` on macOS).
10. Focusing the model surface is enough for its window to be the active one.

## Note on the shared runner

`kit.importCube` passes no `mode`, so it relies on the default `add` with an empty scene. These journeys do not use it.
