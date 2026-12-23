# 🚀️ Draw performance pass (2026-12-22)

**Every cost and gain here is an estimate from reading. Nothing was compiled, run or measured.**

## Manifest canvas, native path and incremental derivation (package 7, 22 Dec)

Nothing below was compiled or run. The wgpu part is the least certain: it was written across five crates without a compiler.

### Failures and open items (first)

- **The inline array still exists** for a render with no content receiver: draw's `project_scene` (tests, benches), a headless render, and a native canvas app without the authored raster permission (the shell advertises no receiver there). Neither shell takes it for draw.
- **Readers clone per publication:** `canvas_layers` assembles one `Vec<T>` from the per-chunk records each time the picture or overlay changes (no parsing, but linear), once per reader type.
- **Still linear:** finding the first selected id in the outline index, the artboard maximum over per-root extents, comparing the selection list, the manifest lane text.
- The overlay is still not a record protocol: changed text chunks cross.
- The new module adds a source file to the retained-tree nodes crate (source-boundary budget not checked).
- **1,024 limit unchanged.**

### Done

- Native path: the shell advertises content for canvas 2d, `receive_manifest` in the retained merge parses each chunk once when it arrives, the canvas paint publishes page requests (16 at a time) and releases them, a retired window drops its content.
- One accessor, `canvas_layers::<T>` (with `canvas_meta_layers`, `canvas_layer_count`), in `semio_ui_retained_tree::canvas_content`; all native canvas readers use it.
- Outline ids and artboard extents are kept per root and follow the changed roots: 50 layers, one change = one walk and one measurement (test).
- The selection is its own chunk record, serialised only when it changes: one group (test).

## Manifest canvas, second pass (package 6, 22 Dec)

Nothing below was compiled or run.

### Failures and open items (first)

- **wgpu still does not use the manifest.** Only the content store exists (`🧬️contract/🚚️window-resource/🧊️content-store`, parse once per body, twin of the React store). Not wired: the shell's content advertisement, its page requests, the retained merge and the canvas readers. Three agents were editing the wgpu canvas. GPU geometry per chunk is not planned as stated: scopes and mattes span chunks, pattern clip bands and tiles are in screen space, so only parsed records are safely cacheable.
- **One inline array path remains, for a real host:** the native wgpu shell advertises its scene receiver with offset 0 (no content), as does any render without a receiver (`project_scene`: tests, benches).
- **Not incremental:** after a document change, outline ids, artboard measurement and the outline are recomputed over the whole document (cached only across camera moves and drags). `selectionIds` in the meta record is serialised in full every repaint. The manifest lane text is rebuilt from all entries after a patch; its carrier is keyed, so only changed leaves cross.
- **Scene limit 1,024 unchanged;** raising it waits for the first compile.

### Done

- Scenes with images publish the same manifest beside the paged raster sources (`canvas_manifest_raster_surface`).
- All `project_scene` calls pass the ten arguments (checked by argument count).
- `PictureMemo`: a camera move or drag computes no outline page, artboard size or outline.
- `window_picture_frame_bench` measures build, pan, drag one and drag all through `WindowPicture` at 100, 1,000 and 1,023 layers.

## Manifest canvas (package 5, 22 Dec)

Nothing below was compiled or run.

### Failures and open items (first)

- **wgpu is unchanged.** It asks for no content, so it gets the whole picture inline and parses it as one string. Its content store and retained-merge support are not built.
- **React is not free of whole strings either:** a receiver without content, and any scene with images (borrowed raster pages), still get the inline array. The fallback path without a content receiver also re-encodes on each `project_scene` call.
- **Scene limit 1,024 stands.** 10,000 and 50,000 exist only as manifest and host fixtures; no real drawing of that size can be shown. The 16 ms budget is unmeasured.
- **Not every step is changed-only.** Encoding, joining and hashing chunks are. Still linear per repaint: the manifest text and its carrier, the clone of the chunk table, outline ids and artboard text measurement, the `selectionIds` in the meta record. Node views cover all layers until the camera is framed. A skipped build or a change of the layer count rebuilds every group.
- **Overlay is not a record protocol.** A move of more than 16 ids is one shared-transform record; everything else in the overlay is resent in changed text chunks.
- Each changed chunk is pushed unasked with its manifest; if it is lost, the host shows the old chunk until its request is answered.
- `bench` through `project_scene` measures the inline path (the manifest path is private to `render`), up to 1,023 layers.
- Existing `project_scene` calls in the view tests lacked the new `labels` argument; fixed there. Other callers not checked.

### Done

- `CanvasManifest` and `canvas_manifest_surface` (plugin SDK): paint-order `{chunk, content, records}` entries, chunks of 8 to 32 KiB, bodies by `SceneContent` reference. One moved layer: 1 group taken in, 1 chunk joined and hashed (2 if it splits), at 1,024, 10,000 and 50,000 layers (`🪟️window/🧪️tests/🗺️canvas-manifest`).
- Draw: `WindowPicture` views only the roots the scene patch replaced (`changes_of`), found by binary search.
- React: chunks are fetched and parsed by digest; arrived chunks paint with the existing progress bar, a changing chunk keeps its old records; `layersJson` is only a name for the record list.
- Replaces the per-root record cache and `SceneKeys::revisions` of package 4.

## Changed-only repaint (package 4, 22 Dec)

Nothing below was compiled or run.

### Failures and open items (first)

- **10,000 layers cannot be shown.** The scene preparation stops at 1,024 nodes and one surface document at 128 UI nodes (about 1.5 MB of layer JSON). The agreed way past the second (manifest lane, chunk bodies as content-addressed window resources) is not built. The 16 ms budget for dragging one layer in 10,000 is therefore neither met nor measured.
- **Guest work is not proportional to the change yet.** Only encoding is. Each repaint still builds `view::nodes` for all layers, computes root revisions, joins the cached texts into one string, chunks and hashes it.
- **wgpu host still parses the whole picture.** Only the React host parses per chunk. The folded text is still one string in both (the React host keeps the records beside it).
- **Overlay is sent in changed chunks, not changed records**, and the React host parses the whole overlay. Dragging all layers resends and reparses all of them.
- **No selection bound was lifted.** One gesture still takes at most 256 hits (fewer with long ids: 8 KiB of targets), keyboard move and delete 4,096. All refuse with an EN/DE notice; none truncates.
- The benchmarks cover chunking, folding and parsing with synthetic records, not draw's `project_scene`.

### Done

- Draw canvas keeps each root layer's encoded records under a revision from `SceneKeys` (Boolean operands and text paths linked): `🖼️canvas/🗃️record-cache`, `SceneKeys::revisions`, `revisions_of` in the mounted visual.
- React host: `🛤️lanes/🧩️records` parses and splits only new chunks; all canvas host readers use it.
- Overlay carrier is keyed by record chunk, with its length header in a leaf of its own.
- Three new notices: `drawing.gesture.selection-capacity`, `keyboard-capacity`, `delete-capacity`.
- SDK test for `keyed_layers_carrier`; frame benchmarks for 100, 1,000 and 10,000 layers (pan, zoom, drag one, drag all, select all).

## Incremental canvas update and large selections (22 Dec)

### Failures and open items (first)
- **Nothing was compiled or run** (test hold). All of it is written, not verified.
- Guest CPU is unchanged: every repaint still projects and serialises the whole picture inside the guest, and during a drag the scene nodes are built twice. Only what crosses the guest boundary shrank.
- Hosts still re-parse the whole folded `layersJson` whenever the picture or the overlay changes (React `parseLayers`, wgpu `serde_json`). At 10,000 layers this is likely above the 16 ms frame target (estimate). Next step: parse picture and overlay separately in the hosts.
- The overlay carrier is paged by position, so it is resent whole when it changes. It holds only preview records, handles and guides.
- A surface document holds 128 nodes; chunking aims at 64 chunks, a picture above about 1.6 MB can exceed it (estimate). The scene caps work (`🏔️large-drawings.md`) owns that limit.
- Lanes published as borrowed resource pages (raster sources, large `layers` lanes of other plugins) are not chunked; inline `layers` lanes are.
- Gestures: a marquee still refuses more than 256 hits (`DRAWING_QUERY_HIT_CAPACITY`), point selections keep their 256 / 8 KiB caps, keyboard movement and delete keep 4,096. These refuse an action, not the render.
- The gesture job still compares each node with all selected paths (bounded today by the 1,024-node scene cap).
- No SDK-level test for `keyed_layers_carrier` itself; chunking and folding are tested in the contract crate.

### The 256 failure
Exact line: `🎬️scene/🎨️paint/📋️prepare/🎯️query/🦀️.rs`, `prepared_selection_bounds`: `if ids.len()>256||…>16384{return Err("Scene selection exceeds identity capacity")}`, propagated by `?` in the editor canvas `project_scene`. The same cap sat in `👁️view` `selection_bounds`, `📋️prepare/🧭️selection` and both TypeScript twins, and in the gesture job `retain_selection_bounds` and the layer grab. All removed. Bounds now ask only for the selected prefixes of each node (`SelectedScenePaths`, `selectedPrefixes`). One box surrounds the selection at any size; above 256 selected layers no per-layer node handles are drawn.

### Incremental update
- No new wire protocol: the retained UI document already is "nodes by key and revision", patches only changed nodes, reorders by key and rejects a patch on a wrong `base_revision` (resync is the existing path, not re-verified here).
- The `layers` lane carrier is now one text leaf per content-defined record chunk, keyed by the first record id (`canvas2d_layer_chunks`, `keyed_layers_carrier`). Hosts concatenate leaves as before. All `scene_surface` canvas users get it without changes.
- An overlay record with `"replaces": true` takes the place of the base records of its id (Rust `folded_layers_json`, TypeScript `canvas2dFoldedLayersJson`; both hosts read the folded text).
- Draw: meta, artboard and document records are the picture; layers that a preview changes, handles, marquee and guides are the overlay. A drag sends only the moved layers' records and the overlay.

## Failures first

- **Nothing was run** (test hold): the culling change, its tests, the bench and the fixture builder are written, not run.
- **The 8 ms pointer and 16 ms frame budgets at 10,000 layers are targets, not results.** By reading, the current code cannot show a 10,000-layer document at all.
- **Only one hot path was fixed** (point picking). The other defects sit in files that changed today and are reported below.
- **Likely functional failure:** selecting more than 256 layers makes the canvas render fail. `prepared_selection_bounds` returns an error (`🎨️paint/📋️prepare/🎯️query/🦀️.rs:72-74`, same cap in the TS twin and `scene_selection_relation`) and `project_scene` propagates it (`🖼️canvas/🦀️.rs:116`). `retain_selection_bounds` also refuses a `selectDirect` or `editNodes` press. Select All on 300 layers should reproduce it. Not changed: it is a shared capacity contract.
- Not traced to the end: opening a document and undo below the scene job (store decode, history), and the host side of the canvas scene (parse and repaint of the record JSON).

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `T` = `…/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down`. Line numbers are from 2026-12-22 about 17:40; the files are still being edited.

**[L]** = the finding only matters once the scene limit (about 1,024 layers or nodes) is lifted. Agent `afadb27e96d331104` owns that (`🏔️large-drawings.md`): `S/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs:54` (`paint_limits`), `:270` (`prepare_source`), and the fixed arrays in prepare, text, trace, raster, booleans, paint, keys and pick.

## Findings, by expected gain

| # | Cost (estimate) | Where | Depends | Owner, proposed fix |
|---|---|---|---|---|
| 1 | Every repaint serialises **every** node with **all** its segments to `DslValue`, then JSON, and sends it across the guest boundary. Happens on each drag preview, hover change, selection change and pan or zoom repaint. Four-segment paths at 10,000 layers: a few MB per frame, tens of ms. No viewport culling, no per-layer reuse. | `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:115,154,280` | grows with N; [L] above 1,024 | canvas and host. Cull to the visible rectangle, then send the document records as a paged lane keyed by build revision (as raster sources are) and only overlays per event. |
| 2 | **Fixed here.** Point picking walked every flattened edge of every path under no bounds test. 1,000 circles of about 100 edges: about 100,000 units per hover, now about 1,000. A new query starts on each pointer move at rest. | `S/…/🎯️query/🦀️.rs` and `🟦️.ts`, `reaches()` on the Point arm | already pays below 1,024 | done |
| 3 | A query runs 32 units per job step and walks all nodes three times (selected paths, selection bounds, pick), also with an empty selection. About 94 steps per hover at 1,000 layers, about 940 at 10,000. | `T/🧵️trace-pointer-job/🦀️.rs:6,203-209`; `E/🖐️gesture-owners/🦀️.rs:181` (one `advance` per step) | yes; [L] for the larger figure | canvas tool and gesture owners. Skip the first two passes when `selected_ids` is empty; loop `advance` until the step context asks to yield; add a spatial index over node bounds. Two tests assert exactly 32 units on the first step. |
| 4 | Each inspector field row calls `drawing_layer_is_locked` for every selected layer (a document walk each): rows x selected x layers. 256 selected of 1,000 and 8 rows: about 1,000,000 layer visits per panel render. Each row also copies all selected ids into its action args. | `E/📌️panels/🔍️properties/🦀️.rs:124,129` | no | properties owner. Compute the lock once per render from one walk; bind the id list once. |
| 5 | `selected_drawing_layers` flattens the whole document into a `Vec`, then compares every layer with every id (layers x ids). Used by properties, context menu, clipboard. Select all at 10,000: 100,000,000 comparisons. | `S/🧬️schema/🌳️layer-tree/🦀️.rs:86` | no; [L] for the large figure | document structure (file changed 17:35). Collect the ids in a `BTreeSet` first. |
| 6 | After each document or config generation the interaction topologies are rebuilt: one `String` per layer, and in the point domain a geometry hash per path plus one `String` per control point. 10,000 squares: about 50,000 allocations per edit or undo. | `E/🕹️interaction/🦀️.rs:61,76`; memo in the framework `🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` | grows with N | interaction. Build the point domain only for selected paths or while `editNodes` is active. |
| 7 | Add, delete, reorder, any image or trace, and changed assets rebuild the whole scene; only same-root edits are patched. Property edit and undo of a property: one O(N) key scan plus changed roots. Open: full build. | `S/🧬️schema/🎬️scene/🔑️keys`, `🧵️mounted/🦀️.rs` `decide`, `patch` | [L] | scene. Keyed insert and remove of roots (named as next step in the 2026-12-04 incremental plan). |
| 8 | Each pointer move of a drag clones the grab (all targets), and the session copies the selection ids. | `T/🧲️snapping/🦀️.rs:152,178`; `E/🖐️gesture-owners/🦀️.rs` `dispatch` | no | snapping. Compare before cloning; keep the grab behind an `Arc`. |
| 9 | Snap indexing is bounded per event (16,384 nodes, then 4,096 segments). Query cost grows with the number of runs. | `T/🧲️snapping/🦀️.rs:12` | [L] | snapping. Reasonable as is; measure. |
| 10 | Layers panel: virtualised rows. `layers_rows` allocates one reference per root on each render; a boolean operand row looks its child up twice (two document walks). | `E/📌️panels/🗂️layers/🦀️.rs:88,131` | no | small; left to the layers panel owner. |

Stroke decoration, effects, text bounds, context menu and gradients: no separate per-event defect found beyond rows 1, 4 and 5; they were not reviewed line by line. The context menu runs on request only.

## Changed

- `S/🧬️schema/🎬️scene/🎨️paint/📋️prepare/🎯️query/🦀️.rs`, `🟦️.ts`: a path node whose painted bounds cannot reach the point (tolerance and rounding included) is skipped. Same picks: contours are closed and the bounds cover every contour point.
- Its unit tests (Rust, TS) and fixture `S/🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/📋️prepare/🎯️query/📦️cull/🔣️.json`, cross-checked with three.js `Box2`.
- `E/🕹️interaction/🧪️tests/⏱️latency-bench/{🦀️.rs,🟦️.ts}`, fixture `…/🧫️fixtures/🐘️large-document/🔣️.json` (1,000, 10,000, 50,000 layers and the two targets), two lines in `🥣️companion/🦀️.rs`.

## Bench

`generated_document(spec, layers)` builds filled squares in rows. The bench is `#[ignore]`: run it in release with `--ignored`. It times record serialisation, both topologies, lookups, eligibility and snapping, writes `drawing-latency.json` to `SEMIO_LATENCY_REPORT_DIR` or the temporary directory, and fails in release above the targets. It follows the norm latency bench; `repo bench` probes cover build speed only. It does not time picking, scene preparation, panel rendering, undo or opening, which need the funded job harness.
