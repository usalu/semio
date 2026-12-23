# 🧭️ Draw user journeys, walked through the code (2026-12-22)

## Failures first
- **Nothing here has run.** No test, typecheck or build (test hold). Only `node --check` on the journey script. All findings come from reading code; all fixes are uncompiled.
- **The playground cannot serve** (`🌐️playground-baseline-dec22.md`), so no journey has run in a browser.

## Breaks still open
| Journey | Break | Where | Owner |
|---|---|---|---|
| text tool, in-place editing (wgpu) | No text overlay: every published edit is cancelled at once, so text cannot be typed. | `🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs:243` `decline_text_overlay` | canvas text: confirmed theirs, not started |
| two users | With a multi-selection, if the other user deletes one selected layer, pressing on a survivor, delete and nudge fault with "A selected layer no longer exists". Whether the framework prunes a remotely deleted id from the selection is unverified. Deletion under a running drag is fine (`mutation.partial`). | `🖌️drawing-session/🦀️.rs:144`, `🖱️canvas-pointer-down/🦀️.rs:291`, `✂️delete-selection/🦀️.rs:59`; an existing canvas-tool test asserts the error, so not changed | open |
| German UI | New layers are stored with English names ("Rectangle", "Star", "Path", "Text") in every language. | `🎯️tool-context/🦀️.rs` `shape_drag_layer` (~l.217–247) and `path_layer` callers | open |
| group enter/leave | No such feature: a canvas click picks the leaf; a group is selected through the layers panel only. | `🧵️trace-pointer-job/🦀️.rs` ~l.231–264 | open (missing feature) |
| WFC sample (both hosts) | Middle press is documented to flood-fill, but both hosts pan on the middle button. Predates this work. | `📐️Canvas2dHost/🗂️layers-session/🟦️.ts` `pointerDown` (`button === 1`) | open |

## Fixed in this pass
- **Right-click drew or changed the selection (React and wgpu).** A secondary press now starts no canvas gesture (`layers-session/🟦️.ts`, wgpu `⌨️scene-input/🦀️.rs`); test in `🖱️input-contract/🟦️.tsx`.
- **That change broke one app, now adapted.** The WFC bitmap input picks a colour with the secondary button. A canvas can now ask for secondary presses with `secondaryPresses: true` on its meta layer; the WFC input window does (Rust test added), both hosts honour it (no host test for the opt-in). Other canvas2d apps: layout and FEM ignore non-primary presses; the remaining ones (mathematical, procedural, flow, vcs, animate, bim, architect, lowpoly, reasoning, forms, norm, remodel, trinity, stdio, puzzle) have no command that reads a button (found by searching for button fields, not by reading each app).
- **wgpu release outside the canvas** now commits, and moves outside keep streaming, as with React's pointer capture. Pointer cancel, focus loss and Escape still cancel. Agreed with the pen agent; test `a_gesture_dragged_out_of_the_canvas_keeps_streaming_and_commits_on_release`.
- **wgpu Shift+1 / Shift+2** fit all / selection through `key_event_matches_chord` (the rule with the shared shifted-digit rows), ignored while typing or with an overlay open; the menu rows show the keys.
- Pen (touch) and wgpu hover: fixed by the pen agent.
- wgpu recent colours (EN/DE heading, typed colours remembered), named swatches, canvas fit rows, swatch-mapping test.

## Journeys, path read
| Journey | Result |
|---|---|
| rectangle, recolour, pencil, snapping drag, gradient handles, menus, copy/paste/in place, undo/redo, zoom/pan, import SVG, export PNG | no break beyond those above |
| pen, node edit | commands and states connected; internals of pen and paths not re-verified |
| brush, eraser | utilities, `erasePaths` and its job registered |
| masks, effects | `layerBlur`, shadow rows and `maskMode` choices are wired to `patchLayers` |
| path operations | preview → apply/cancel rows present; Escape cancels the preview |
| align, transform, layers panel | every action id used is registered (panels still in progress) |
| eyedropper, style copy/paste | eyedropper needs a selection, then applies the clicked style; `mod+alt+v` yields to Draw (integration review) |
| viewer role | pointer verbs are inert in the viewer; zoom and fit work |

## Acceptance scripts (ready, never run)
`✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs` with `🧭️journeys.json`, 18 journeys, one fresh page each:

    node 🧭️journeys.mjs --serve <url> --locale en|de --output <dir> [--journey <name>]

The added journeys check the canvas picture and the JSON export as the saved document; the first nine mostly check the picture and layer counts. **No two-user journey:** the served playground gives no way I found to join two pages to one document. No wgpu browser journey. Selectors, format labels, option order and picture assertions are untested assumptions.
