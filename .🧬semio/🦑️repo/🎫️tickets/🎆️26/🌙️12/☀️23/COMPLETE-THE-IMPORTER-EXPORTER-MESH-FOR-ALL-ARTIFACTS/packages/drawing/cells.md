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

## 2026-12-24, 02:30: peer merges and mounts (not compiled)

- Drawing export: g1-m17 moved the drawing hub bridge into `📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖊️drawing/🦀️.rs`; the leaf was nowhere on disk, so it was written here with one hub layer per drawing layer.
- Layout: g1-m17's hub leaves, route table, ZIP package import and pen/touch pointer changes are merged next to our leaves; hub dependencies, `semio-framework` and the `routes` test target added to the layout-io manifest (lock refresh needed).
- Open in `orphans.py`: three committed SVG importer tests that nothing mounts (`🧵️path-cursor.rs`, `🛤️path/…/🔤️scanner.rs`, `🛤️path/…/🧵️cursor.rs`); not yet checked whether their subjects still exist.
- Shared codec repairs made on the way: jpg `progressive` mount and bit-reader visibility; two DWG dependencies of semio drawing-export.

## Open state at the pause (2026-12-24)

No cell is done: no drawing, layout or note test has run.

- Drawing: the import test `📥️import/🧪️tests/🔬️unit/🦀️.rs` has not produced a result. One fleet attempt compiled about 800 crates without a compile error and hit its 17-minute limit. The one-hour resubmission's output file (`fleet-drawing-import.txt`) was replaced by a pause notice attributed to the coordinator.
- Layout: merged and mounted, never compiled; lock reported refreshed at about 02:50; test not submitted.
- Note: only manifest additions; md, docx and html not implemented.
- Next: drawing import test, the other drawing tests from `cells-drawing.md`, then layout, then note.
