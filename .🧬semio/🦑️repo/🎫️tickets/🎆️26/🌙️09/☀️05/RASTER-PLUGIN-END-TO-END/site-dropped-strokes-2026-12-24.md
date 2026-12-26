# When a stroke or gesture is dropped (read in `l2n`, `🖌️Paint2dHost/✍️editing/🟦️.tsx`, 2026-12-24)

| Case | Today | With `dropped-stroke-notices-on-l2n.patch` |
| --- | --- | --- |
| no selected pixel layer | notice "Select a pixel layer to edit" (not silent; in the old bundle half hidden behind the Utilities button; the newer bundle puts a chip at the top with "Add pixel layer") | unchanged |
| layer locked, content layer, alpha locked, mask retouch, no source point | notice | unchanged |
| **hidden layer**, brush, eraser, pencil, gradient, fill, magic eraser, retouch | **silent** (no visibility check before sending) | notice "This layer is hidden…" (EN, DE) |
| hidden layer, rectangle, ellipse, lasso, wand, bucket through `run` | **silent return** | notice |
| those same gestures while an edit is still running or the selection source is not ready | **silent return** | notice "The last change is still being applied…" (EN, DE) |
| canvas not ready yet (`!ready`) | silent | unchanged (milliseconds at start) |

Patch: TypeScript only, dry-run clean on `l2n`, two fixture rows added. **Not run** (no test runs during the build).

## Selection after reload or undo
Not done. The paint target is `selected[0]` of the "layers" selection; nothing on the page restores it. A page-side fallback to the top layer would paint into a layer the tree does not show as selected. The right place is the guest: after loading a document and after undo or redo, select the top pixel layer when the selection names no existing layer.

## The observed loss (6185), exact sequence of the script
Synthetic `KeyboardEvent` keydown (`code: Key…`) on `document.activeElement` or `window`; synthetic pointer events via `elementFromPoint`. Every 8 s one step, counter i from 1: i%10==0 → ⌘Z; i%10==1 (i>1) → ⇧⌘Z; otherwise, if i%7==0 key `e`, if i%7==3 key `b`, then a stroke from (140+(i·37)%420, 150+(i·53)%440) to (+90+(i%5)·20, +(i%3)·20), capped at (600, 620). Steps 1–3 painted (key `b` before step 3); **the stroke of step 4 was already ignored, with no key between**, so the loss is not an undo or a tool key. It did not recur in a second run without any scripted key (49 strokes). Cause not found.
