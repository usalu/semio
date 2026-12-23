# 🖍️ Package `drawing`: drawing, layout, note

State on 2026-12-23 22:15. **No cell is done: nothing has been compiled or tested.**

| artifact | state | detail |
| --- | --- | --- |
| drawing | all target leaves written, declared and mounted | `cells-drawing.md` (per cell, test batch) |
| layout | all target leaves written, declared and mounted | `cells-layout.md` (per cell, test batch) |
| note | only Cargo manifests changed; all target cells open | `cells-note.md` (next steps) |

## Next, in this order (brief, 22:12: finish one artifact before the next, one subagent at a time)
1. Wait for the coordinator's lock refresh ("manifests ready" sent for drawing, layout and note). Queue no build before it.
2. Drawing: run the batch in `cells-drawing.md`, fix until green.
3. Layout: run the batch in `cells-layout.md`, fix until green.
4. Note: implement from `cells-note.md`, then test.
