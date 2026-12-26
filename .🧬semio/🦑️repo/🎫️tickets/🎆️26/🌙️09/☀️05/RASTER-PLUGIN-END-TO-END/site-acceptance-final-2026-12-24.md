# Acceptance on 6179 (`site-w`, 2026-12-24, from about 22:05)

In the desktop app's built-in browser on 127.0.0.1:6179, a background pane on a busy machine. No other browser, no real image files (all generated in the page), no real pen or touch.

## Blockers
| What | Seen |
| --- | --- |
| Importing a 1000×1000 JPEG stops the plugin after 108 s | `guest-panic: index out of bounds: the len is 9 but the index is 9`, `atomic-actor-send.rs:55`. Fix in `actor-wire-length-prefix-on-l2n.patch`, not in this build. Larger photos (3000², 3900×3000, 4032×3024) were not tried: same path |
| Actions › Set Active Example (Sunset) stops the plugin | `original-turn.native-return-refused: InvariantViolated: typed producer changed its original action storage or factory`, on a fresh document |

## Other findings
- A fresh document has no layer and starts on a selection tool. A drag then does nothing and clears the layer selection; painting needs B first.
- "Add pixel layer" adds the layer and does not select it.
- `[` and `]` change nothing that is painted until the Tool panel has been opened once; afterwards they work, also with it closed.
- The layer selection gets lost during continuous painting, without a key or undo in between; the notice "Select a pixel layer to edit" then appears.
- A full restore after reload takes about 40 to 60 s for a small document, about 2.5 minutes after 60 strokes.

## Works
| Item | Result |
| --- | --- |
| brush, eraser, pencil, Actions › Larger Brush | paint, appear in History |
| undo, redo (⌘Z, ⇧⌘Z) | exact |
| reload with strokes, and with a photo | everything back |
| PNG import 500×500 | about 26 s |
| Export PNG (form, then Execute) | pixel-exact: 0 of 250,000 differ |
| Export Document, wipe storage, Import Document (1 MB with photo) | restored |
| second tab | waits with the notice, takes over when the first leaves, work intact |
| German | menus, panels and settings translated |
| document after the crashes | intact up to the last saved change |

## 15 minutes of continuous painting
Page-made pointer events and keys, one step every 10 s: 68 strokes (brush and eraser), 8 undos, 8 redos, 84 steps.

- No crash, no console error; the page's own JavaScript heap ended at 83 MB (the plugin's worker memory is not in that figure).
- The selection was lost 8 times (steps 1–4, 18, 29, 39, 78), each time swallowing the next stroke until the script clicked the layer again; the notice showed every time.
- After a reload the picture and the history are the same. Redrawing this 60-stroke document took about 2.5 minutes, tile by tile with a progress bar and "Cancel rendering".
