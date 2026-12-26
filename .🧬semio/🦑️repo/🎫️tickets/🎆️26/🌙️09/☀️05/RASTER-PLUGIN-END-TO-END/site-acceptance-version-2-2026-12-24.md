# Acceptance run on version 2 (hand-made copy, `http://127.0.0.1:6185`, 2026-12-24, 20:08–20:52)

Plugin of version 2; page bundle still old except `press` and the preview matrix. Built-in browser, 1024×768, pane in the background (timers throttled). Test images generated in the page.

## Fails

| Item | Observation |
| --- | --- |
| **Photo import** | 256² PNG (52 KB) into a fresh, unedited document crashes after ~37 s: `original-turn.native-return-refused: member.publication: operation output payload extent exhausted`. 256² JPEG the same. Larger sizes and "after one edit" not tried: not needed, edits are not the cause. |
| **Archive round trip** | Export Document (2,870 bytes, three strokes and an erase), storage wiped, Import Document of those bytes: crash, `wasm trap: out of bounds memory access`. |
| Brush size keys `]` `[` | no effect; strokes drawn after three `]` and six `[` are all 26 px wide in the exported PNG |
| Second tab | it shows the document and its stroke reaches the first tab; the first tab then shows "Unsaved: The folder changed outside this app" and ignores its own next stroke. Nothing already saved was lost. |
| Layer selection (seen once) | in a scripted run with synthetic keys (`z` with ⌘ for undo/redo, `b`, `e`) the layer lost its selection after three strokes: "Select a pixel layer to edit", strokes silently ignored, clicking the layer row and Alt+Down did not restore it; reload did. Trigger not isolated; did not recur without synthetic keys. |
| New document | empty, no layer; one has to be added before painting (old bundle, no example) |

## Works

| Item | Observation |
| --- | --- |
| Brush | lands under the pointer, navigator follows, history row per stroke |
| Eraser | erases across strokes |
| Undo, redo (⌘Z, ⇧⌘Z) | yes |
| Reload | strokes, erase and layer come back |
| PNG export | equals the screen to the pixel (positions, erased gap, colour 40,120,220; 512×512) |
| 15 minutes of work | 49 scripted strokes (synthetic pointer events, about one per 20 s because the background pane slows timers) plus real strokes: all in the history, no console error, no crash, layer stayed selected, JS heap 54 → 69 MB (peak 161) |

## Not tested

Pencil (no key found, tool not selected from the row), eraser sizes, example, German (unchanged bundle; worked on 6177), import times, reload with a photo and large sizes (no import works), real files from disk (for the user).
