
## Base additions by STACK (added before porting; not from a patch)
- Source fix of the first build: notices retire as records (fix-notice-retirement.py: diagnostic notice module + test, generation3d geometry value).
- Source fix of the first build: the 2D operator-fault notice uses {message} in both languages (fix-operator-fault-notice.py: preview-eval tool-run + operator-fault tests).
- 111 files that the carried source left out, copied from the live tree (list: 🗑️generated/second-build/additions.files).
- No lock file was refreshed yet: once, after both port logs report done.
# Port (a) into release27: 2D, flow, shell

Method: per patch a 3-way merge (`git merge-file` on temp copies; base = tree the patch was written on) into R. Nothing compiled.

- 99-remove-readtext: 75 files, clean.
- e1-preview-shown: 40 files. Hand-resolved: flow preview `✏️drawing/🦀️.rs` rewritten on channel 27 WITHOUT the kept-picture cache of c-2/c-3 (not ported): `shown_drawing_picture` builds every call. Doubts: preview windows, owner framers, retained `SetPreviewOff` arm.
- e3-export-and-run: 27 files; hand-resolved flow window (evaluation capability on channel 27 payload), dispatch, editor actions, svg-file halted check, drawing import doc. refresh-scope rows skipped (c-1 absent).
- e2-operator-inputs: 18 files; draw values hex_color merged; param_patch change applied to 2D node-graph-edit (foundation file absent); 3D requested.
- fix-2d-editor-commands-dependencies (1), examples (44, new files), viewer examples (3): clean.
- flow 05 (12 files), 06 (5), 07 (11; no binary lane in channel 27, only the signature change kept), 08 (3), 09 (11): applied.
- c-4 (8), c-7 (8), c-8 (4), c-9 (6), c-10 (2), c-11 (2): applied. Check c-8/c-11 wire laws: they sit on 3D patch 423 (wires module).
- flow 20 playbook (12), speed-next 02 (2), 03 (2): applied; two playbook hunks took the patch side.
- f1 fit buttons: 6 TS files (canvas and world hosts hand-edited).
- e4 (newest, 17:41) : 16 files; refresh-scope files skipped (c-1); flow window `render` takes `hover` (no revisioned payload cache in channel 27); drawing picks/marks built without cache. Doubts: flow window, drawing marks.
- e5 inspector: 13 files; refresh-scope rows skipped.
- b6 (framework part only, for 3D 300-309): plugin `file_transfer` module + tests + schema + schema index, `bilingual_line`, refusal. 2D routes NOT moved onto it (their b6 hunks sit on b4).
- b7 graph authoring applied whole (2D+3D+foundation crate `graph-authoring`, new workspace member: check root/plugin Cargo members and lock); param_patch list arm moved into foundation; 2D setClusterView rejects hand-applied; length_unit removed from c-8/c-11/b7 laws (b4 absent).
- b3 scene cache receipt: applied clean (5 files).
- LEFT OUT 18-dxf-import: channel 27's DXF reader already covers splines, MTEXT, LWPOLYLINE, faces and strips the BOM; the patch is a rewrite of the older reader (its partial hunks were restored).
- LEFT OUT b5-vector-faults: needs 18, touches the 3D agent's DWG files, and breaks gis without the held b5g.
- Test fixes: add-widget oracle had one `../` too many; graph-authoring clipboard oracle built its top graph without `multigraph`.
- Also left out: b4, c-1, c-2, c-3, c-5, c-6, c-12..c-15, flow 10 (not needed by any P1/P2 item once ported without caches), b2 (not asked). 409 (optional) not taken.

## TypeScript runs (bun / vitest, one at a time, peak 520 MB)
All pass (flow preview drawing, editor oracles, examples, import wiring, graph-authoring oracles, file-transfer, operator inputs 27, view-fit, path-reuse, pick-select) EXCEPT `draw/.../🧾️descriptor.test.ts`: expected until `@semio-tech/flow-extension-draw-rust` is packaged again. `geometry`, camera-ownership and preview-eval `🟦️.ts` files register no bun tests.

## After the build
Refresh locks (new crate `semio-s-procedural-core-graph-authoring`, new dependency edge dispatch -> flow-preview); package the draw extension; `components describe` for generation2d (new actions setPreviewOff, setClusterView, flowEvalCancel, evaluate).

## Added directly in release27 (24 Dec, after the port)

No patch files; the old channel-26 `e4.patch`/`e5.patch` are not updated.

- Picture cache (c-2/c-3 idea): `shown_drawing_picture` keeps the painted drawing per canvas prefix. Repaint only when the visible slots (widget, handle, drawing value), pick domain/prefix or a scene-read stamp change; selection, hover, camera, extra records and values that draw nothing reuse it. `drawing_picture_builds()`; law `a_kept_picture_paints_only_what_changed`, fixture `🗃️kept-picture`, `lodash` oracle. New `drawing_scene_stamp` / `DrawingSceneStamp` (scene-pages + both re-exports). Marked outlines now carry `pickId`. `DrawingBuild` removed.
- Hover: `Canvas2dHost/🔦️mark-layer` (new), layers session paints marks on its own canvas; hover and selection echoes never repaint the drawing; hover told to the app once per frame; text is picked by its line box; path contours cached with a box reject. Law `🧪️tests/🔦️mark-layer` (registered in the renderer vitest config).
- Also in the live tree (not patch-related): canvas document originals in the layers session (cap 4, `disposeOriginals`, `canvasOriginalImageInfo`); `pointerleave` that releases a capture now ends the contact; `fireEvent.select` in the UI test harness; fakes of `original-cap`/`scene-cache` completed, `original-cap` constructor position, `scene-cache` parse list (the shared record cache no longer reparses a recent scene).
- Runs: renderer vitest `Canvas2dHost` 35 files / 333 tests on release27 (framework copy), 34 / 331 on live; react-renderer 2 / 11; bun 63 on release27 copy, 22 on live, kept-picture + shown-drawings 14. Rust: read only, nothing compiled. No TypeScript typecheck, no browser run.
