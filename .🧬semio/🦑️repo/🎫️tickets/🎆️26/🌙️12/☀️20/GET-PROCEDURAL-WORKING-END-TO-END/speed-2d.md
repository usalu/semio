# 🏎️ Speed analysis: generation2d, 2D parts (23 Dec)

Static reading of the live tree (stack A applied) and the stack B patch notes. **Nothing was built, run or measured.** Counts are read off the code; ms are never claimed. Flow evaluation, re-runs, cache keys, extension turns/grants and host timers: see [speed-3d.md](speed-3d.md) (not present yet when this was written).

Path roots:
- `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`
- `SP` = `O/🌊️flow/🖍️drawing/📨️scene-pages/🦀️.rs`, `PD` = `O/🌊️flow/🖼️preview/✏️drawing/🦀️.rs`
- `C2` = `O/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`

## Ranking (by expected user-visible latency)

| # | cost | hits |
|---|---|---|
|1|drawing content is read in serial 8 KiB pages; blank until the first page; everything re-parsed per page|slider, add node, open|
|2|editor commands default to `UiDirtyScope::Full`, including no-ops and every page|hover, click, wheel, all of 1|
|3|each refresh rebuilds preview and graph payloads from scratch|all, grows with widgets|
|4|canvas repaint rebuilds every path and composites per styled shape|pan, zoom, hover, drag|
|5|O(document) copies and JSON per command and poll|slider, add node, 30+ widgets|
|6|export restarts after each unread drawing|export|

## 1. Scene paging

**Trace.** Evaluation settles → one `readScene` is emitted, only when no work and no extension call is left (`G/🧵️preview-eval/🦀️.rs:278-281`). Each answer is a `flowEvalResolve` command that asks for exactly one next page or drawing (`G/✏️editor/🧵️retained-commands/🦀️.rs` scene-reply branch ending at :298; `SP:316-330`).

**Counts, per new drawing handle that is not a plain rectangle:**
- round trips = `ceil(bytes / 8192)` (`SP` `DRAWING_SCENE_PAGE_BYTES`), strictly serial, drawings one after another (`SP:203-210`). The 4 MiB cap gives 512.
- every drawing anywhere in the evaluation is read, intermediates included (`PD:13-37`, `SP:355`).
- one 5 000 ms delayed command per page (`G/🧵️preview-eval/🦀️.rs:296-305`). It fires even after the page arrived, is stale, and still costs a command plus a full refresh (item 2).
- `scene_layers_from_read` parses **all** arrived nodes on every render (`PD:192-193`). If a render follows each page, parsed bytes are about `8 KiB × N(N+1)/2`: arithmetic gives ~64 MiB for a 1 MiB drawing and ~1 GiB at 4 MiB. Completed drawings are parsed again on every later render too.
- `drawing_scene_read` clones the whole text (`SP:146`), also just to read `attempt` (`SP:235`); `evaluated_drawing_handles` re-parses the whole `eval_json` on each call (`SP:266,272,301,318`).
- **Blank preview:** a new handle has no read, so it draws nothing (`PD:186-190,275-283`; only rectangles carry a projection). So each value change removes the shape until evaluation settles *and* page 1 returns, then shows "Reading drawing n %".

**Fix.**
1. Keep the last complete layers per producing widget/output until the new handle is complete or has its first page. No blank frames.
2. Cache parsed layers per handle and append only the new page's nodes.
3. Request a drawing as soon as its producing node finishes, several pages and drawings in flight, previewed outputs first.
4. Larger answers over the binary lane (`c4a`), using self-contained scene chunks (content-reference step 5) so layers are content-addressed and go out through `canvas_manifest_surface` (`O/🔌️plugin/🪟️window/🗺️canvas-manifest/🦀️.rs`), which generation2d does not use today (`G/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs` calls `scene_surface`).
5. One deadline per drawing, re-armed or cancelled on answer.

**Measure.** Neutral fixture (N drawings of given byte sizes) driven through the existing scene-replies law (`G/🧵️preview-eval/🧪️tests/📨️scene-replies`): count `readScene` calls, deadline commands, nodes parsed, renders with zero layers between two complete pictures (target 0). In the browser: `performance.mark` from the value commit to first and to complete paint.

## 2. Full refresh as the default

**Trace.** `Emit::default()` sets `ui_scope: UiDirtyScope::default()` (`O/🔌️plugin/📜️declaration/📨️emission/🦀️.rs:150`), and that default is `Full` (`🧰️framework/🔨️modules/🎠️kernel/🖼️ui/🦀️.rs:22-25`). The scope travels into the completion (`O/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:94-98,628`). A refresh renders every requested window and panel, then serialises and hashes each to decide what to send (`O/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🖥️surface-render/🦀️.rs:189,231`), and calls `pending_effects` (item 5).

**Who gets Full in the editor:**
- `canvasPointerDown/Move/Up`, `canvasWheel`: handlers return `Emit::default()` (`G/✏️editor/🎮️commands/⬇️canvas-pointer-down/🦀️.rs:16`, `⬆️canvas-pointer-up:22`, `🛞️canvas-wheel:16`, `🖱️canvas-pointer-move`).
- **Every hover sample** goes to the guest: the layers carry no meta record, so `wantsHover()` is true (`C2/🗂️layers-session/🟦️.ts:585-586,702-705`), though the command does nothing. One in flight, coalesced (`C2/👆️pointer-lane/🟦️.ts`).
- evaluation ticks, extension replies and scene pages (`G/✏️editor/🧵️retained-commands/🦀️.rs:298,317,465-500`).
- Slider rows are already narrowed (`G/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs:207-224`), but the tick and reply commands that follow undo that.
- The **viewer already does it right** (`None` or preview only: `G/👁️viewer/🌐️flow-eval/👷️work.rs:21-23,129,145,155-164`).

**Fix.** Port the viewer's scopes to the editor: reply intake `None`; tick `None` unless the evaluation text or status changed; scene page = the owning preview body; pointer and wheel `None`. Publish `hover: false` on the preview's meta record so hover stays in the host. Then make `None` the framework default so a full refresh is a declared choice (all call sites by hand, greenfield).

**Measure.** Law per command: expected `ui_scope` in a language-agnostic table. Count `app.render` calls per interaction (one hover sweep must give 0).

## 3. Payload rebuild per refresh

**Preview** (`…/✏️edit/🪟️windows/👁️preview/🦀️.rs` `render_with_text`): parse the whole `eval_json` (`PD:322-326`), clone and parse every scene (item 1), build `Value` layers, stringify, chunk (`O/🔌️plugin/🪟️window/🦀️.rs:97-153`), then section serialise and hash. Nothing is kept between renders. Chunk reuse on the wire works, but ids embed the content handle (`PD:238-250`), so every record of a changed drawing is resent.

**Flow window** (`G/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs`): DAG projection (:142), the **whole operator catalogue rebuilt each render** (:81, `O/🌊️flow/🗂️catalogue/🦀️.rs:443-445`; only the app catalogue is cached per registry generation, :374-377), `host_snapshot_json`, `eval_json` copy and `status_json` (:151, `O/🌊️flow/🖥️host/🌊️node-graph-extras/🦀️.rs:24-41`). The host then parses `eval_json` in several NodeGraph parts (`O/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/{⏳️evaluation,✋️provisional,🗂️cluster-level,🎛️operator-inputs,♿️outline}`).

**Fix.** Memoise by key: preview layers by (scene handle) and picture by (eval revision, show mode); graph spine by (document revision), eval/status lanes by their revision; operator records by registry generation. Use `CanvasManifest::patch` for the preview.

**Measure.** Counters in a render law over the 30+ widget fixture: bytes serialised and JSON parses on a second render with no change (target 0), and on a one-slider change.

## 4. Canvas painting

**Web.** `renderFrame` filters and maps all records each frame (`C2/🗂️layers-session/🟦️.ts:367`) and for each shape converts segments to an SVG string and a new `Path2D`, clips included (`C2/🎨️paint/🟦️.ts:128-129,185,193`). No path cache, no viewport culling. Every layer with `opacity ≠ 1` or a blend mode is painted to an offscreen full-size surface and composited (`C2/🎨️paint/🟦️.ts:355-359`): cost is styled shapes × canvas pixels, per frame.

**Native (wgpu).** Layers are cached per publication, but the lookup key clones the whole `layers_json` each call (`🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧊️canvas-content/🦀️.rs:188-193`). Each frame re-flattens and re-tessellates every shape (`O/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs:100-103,164-166,186-193`). The manifest is inlined for this target (`canvas_manifest_surface` doc).

**Fix.** `WeakMap<record, {path, bounds}>`; cull by bounds; blend in place when the layer is a single fill or stroke; retain the static picture as a bitmap during pan and repaint on settle. Native: cache contours and trapezoids per (record id, scale bucket), transform on pan; key the cache by publication id.

**Measure.** Count `new Path2D` and offscreen composites per frame with a recording 2D context (pan must build 0 paths after the first frame). Frame time from `performance.measure` around `renderFrame`. Compare pixels against `resvg` for the same fixture.

## 5. Command path: event → mutation → store

Per interaction:
- add node: `with_host` clones the whole host snapshot and builds a host to produce the mutation (`G/✏️editor/🎮️commands/🧩️add-widget`, `G/🧬️schema/🦀️.rs:71-75`, `O/🌊️flow/🖥️host/🏁️host-close/🦀️.rs:104-105`).
- every `pending_effects` poll serialises the whole host snapshot to JSON to hash it, twice with both preview targets (`G/✏️editor/🎮️commands/⏱️flow-eval-tick/🦀️.rs:35-41`, `G/✏️editor/🕹️play-app-editor/🦀️.rs:434-441`), and walks widgets for unserved kinds.
- every tick clones the snapshot again (`G/🧬️schema/🦀️.rs:95-96`) and copies `eval_json` (`⏱️flow-eval-tick/🦀️.rs:48`).
- slider drag: per coalesced sample one `nodeGraphEdit` → provisional generation → preview owed → tick → extension calls and replies (speed-3d) → text scan command (`G/✏️editor/🧵️retained-commands/🦀️.rs` hop, `scan_effect`; removed by B `99`) → item 1.

**Fix.** Digest = store revision + provisional generation + config revision, no serialisation. One host kept per session and patched by mutations. Compare `eval_json` by revision.

**Measure.** Count snapshot clones and `to_json_string` calls per command in a law over 5 and 50 widgets; the counts must not grow with size.

## 6. Export

`ExportWork` reads an unread drawing by emitting one `readScene` and **completing** (`G/✏️editor/📤️svg-file/🦀️.rs:70-80`); after its last page `exportDocument` is dispatched anew and the capture and steps start over (retained-commands :295-298). D unread drawings → D restarts, plus the pages of item 1. Usually the preview has read them already, so it is one pass with one step per wire/scene and one download effect. No export without an open preview. While paging there is a toast, no progress and no cancel (CLAUDE.md asks for both).

**Fix.** Keep the export job alive with a progress preview while pages arrive; same parallel reader as item 1. **Measure.** Restarts and round trips per export (target 1 job).

## What stack B changes for these

| patch | effect here |
|---|---|
|`99-remove-readtext`|removes the text reply/scan route: one command and one refresh less after each settled tick; text now arrives only as scene pages (item 1)|
|`b3-scene-cache-receipt`|draw component keeps the paged scene, so no re-flatten per page when the turn grant covers it; below that it still reflattens per page. Page count unchanged|
|`c1`, `c1b`, `c3`|content store and read door; nothing in the preview calls them|
|`c4a-binary-lane`|adds the lane; `readScene` is not moved onto it|
|`b4`, `18`, `b5`|import/export units and faults; no hot-path change seen|
|`b6-file-transfer`|import becomes stepped with progress and cancel; export shares the download helper|
|`b7`|long cluster paste becomes stepped|
|3D patches|shared flow and import paths only; see speed-3d|

No B patch addresses items 2, 3, 4 or 6.

## Not traced

- Whether a shell short-circuits a `Full` scope for a command with no revision change before rendering; the counters in item 2 settle it.
- Whether intermediate renders happen between all page replies (assumed by the percent note).
- Latency of one extension round trip (speed-3d).
- Side finding, not speed: `C2/🔤️text-edit/🟦️.tsx:11` and `C2/🎯️keyboard-cursor/🟦️.tsx:19` `JSON.parse(layersJson)`, which for a manifest picture is only a `canvas2d:picture:N` name. Relevant once item 1 fix 4 puts generation2d on the manifest.

## Shared flow part
See the section "Flow, host and extension path (shared with 2D)" in [speed-3d.md](speed-3d.md); it lists the overlaps with C1–C5.

# 📐️ Design: work per command independent of graph size

Design only; nothing built, run or measured. Line numbers: **live tree** (stack A). Revised 23 Dec after [the 3D review](speed-2d-design-review-3d.md). "n" = widgets + wires.
Extra roots: `G3` = `G` with `🧊️generation3d`; `H` = `O/🌊️flow/🖥️host`; `E` = `O/🏪️store/⚙️engine`; `P` = `O/🔌️plugin`.

## Where the whole graph is copied or walked

| path | copy / walk |
|---|---|
|add, remove, connect, reorganise|2D `with_host` (`G/✏️editor/🎮️commands/{🧩️add-widget:54, ➖️remove-widget:25, 🔌️connect-media-ports:24, 🗺️reorganize:19, ✏️node-graph-edit:102}`), 3D `GraphEditor` over it (`G3/✏️editor/🎮️commands/{✏️node-graph-edit:65, 🧩️add-widget:126, 🗺️reorganize:34, 🧭️transforms:444, 🥽️edit-mesh-selection:104}`) → `H/🏁️host-close:105` clones → `H/✏️host-authoring/🏗️construction-and-registry:52,99` dedup + full DAG build|
|inside each host edit|second copy as history baseline (`H/🌳️host-evaluation-history/⏪️undo-redo-history:181,188-206`), `rebuild_dag` (`…/🔄️seeds-outputs-and-dag-sync:148,176`), linear id scans, all wires collected for the cycle test (`H/✏️host-authoring/🔗️synapse-and-port-editing:39-40`)|
|store commit, every editor|`E/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history:422` clones the pre-snapshot, `:479` applies the diff; diffs, inverses and central apply find targets by linear search|
|evaluation tick|`host_with_session` clones (`G/🧬️schema:96`, `G3/🧬️schema:209`, `G3/🧵️preview-eval/⏱️tick-and-resolve:93,217`); tree, seeds, `TreeSnapshot` and dirty hash over every neuron (`H/…/🧮️evaluation-steps-and-tree-building:109-113`); walk copies every clean output (`O/🧠️neural/⚙️engine/🦀️.rs:210`); `eval_json` for all widgets (steps `:136`)|
|poll, hop (2D)|`to_json_string(&host_snapshot)` (`G/✏️editor/🎮️commands/⏱️flow-eval-tick:36-39`); removed by C `c-5`|
|typed parameter|2D `setNodeParam` goes through a host (`✏️node-graph-edit:98,102`); 3D emits `change_widget_input` without one (`:63,98`), the model to copy|
|overlays|generate clones the document (`G3/🧬️schema:148-152`); scrub and gumball fold leaves onto a clone (`G3/✏️editor/🛠️preview-and-flow-eval-window-command-work:303,392`)|

## How a change reaches the app (commit outcome on the existing view; no new notification)

`handle` returns the leaves (`P/📜️declaration/🪟️surface/✏️artifact-editor-trait:378`); nothing runs after the commit (`pending_effects`, `:459`, is a poll). Remote batches (`O/🏪️store/🔄️sync/📡️actor-message-bytes-status-and-events:202`) and checkout (`E/🎞️live/…/🛰️history-lane-commands-and-outbound:42`) never pass the app.

**The editor's undo and redo** are framework-reserved: `P/🧵️instance/🖼️render/📥️staging/📜️history-view:49-50` → `E/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump:211` → tail step (`…/🚦️cursor-admission-dispatch-and-apply-batch:205`, head swaps `:233,240`) or re-projection (`E/🎞️live/…/🎞️event-sourced-history-reprojection:194,315`). (`H/…/⏪️undo-redo-history:275,294` is the flow host's private history, deleted by D4.)

**The framework already knows each command's outcome.** A command's leaves commit as one batch with one `generation += 1` (`E/🧳️bundle/📬️commit:48`), which returns `LaneItemReceipt { generation_before, generation_after }` (`:52`). The publication reads it next to the operation id and revision (`P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit:260-276`, `record_typed_operation_lane`, `P/🧵️instance/📨️dispatch/📥️staging/📤️emit:632`). It is carried to the app with the data it already gets:

```
ArtifactCommitOutcome { operation_id, generation_before, generation_after, revision_before, revision_after,
                        operations: u32, digest: [u8; 32] }   // over encode_op of the committed batch, pages included
```

- **Kept** by the instance, the last 8, written in the `Published` arm (`:260-276`, not inside `record_typed_operation_lane`, which returns early on a fault). A rejected or refused command writes none; publication demands the exact admitted `(generation, revision)` (`E/🧳️bundle/🦀️.rs:189`), so a command that loses a race is refused.
- **Digest:** computed where the batch is admitted (`…/📬️typed-operation-unit:503-512`), which holds the final ops, stepped, O(ops).
- **Carried** in `AppOperationContext.commits` (`P/📜️declaration/👁️view/🪪️operation-contexts:8`; built at `P/🧵️retained-command/🏭️producer:32`, `…/📨️dispatch/📥️staging/⌨️typed-command:547`, `…/🧷️command-routes/📥️staging/🚦️actions:575`, plus test literals) and, for the poll, by a builder on `ArtifactPendingView` (`…/🖼️render/📥️staging/🪟️projections:231`).
- **Readers:** plugin guests only. Neither struct has a serialisation derive, so it crosses no wire: hub, native shell and MCP do not change. `LaneItemReceipt` is unchanged.

A command records `pending[operation_id]` = **every** op it returns, graph leaf or not (generate-mode values, camera, renames too), or the chain breaks. The graph, at key `(g, R)`, advances to the shown snapshot:

| condition | action |
|---|---|
|shown key is `(g, R)`|keep (a commit may still be in flight)|
|outcomes chain from `(g, R)` to the shown key (each `before` equals the previous `after`, generation and revision) **and** each link's `operations` and `digest` equal those of its pending ops|apply those ops in order, adopt the shown alias and key|
|anything else: undo, redo, remote, checkout, reopen, rejected command, a commit by another route, more than 8 links|rebuild, stepped, with progress and cancel; drop pending|
|the store is replaced (document load `P/🧵️instance/🪢️members/📥️staging/🗃️document-load:30`, archive load, genesis); generation restarts at 0|clear outcomes and pending, rebuild|

The digest is needed because the framework rewrites batches: a slider scrub release commits the press's net ops (`P/🛠️tool-machine/🧵️settlement:65-72`), and a typing run commits its earlier ops under the command that ended it (`…/⌨️typing/✍️edit:86`). A match stays incremental, a mismatch rebuilds; no per-path knowledge.

**Render never builds or advances:** its view has `operation: None` (`P/📜️declaration/👁️view/🔭️artifact-view:94-99`) and may show an overlay or a time-travel snapshot under the live key. It reads the graph published by the last command step or poll; the advance runs in the poll (committed snapshot) or a retained step on `input.snapshot`.

**A command during a rebuild waits** for it (retained route, stepped, cancellable). A synchronous reduce cannot, so every command that reads the graph must be a retained route.

No content comparison and no guess: a remote batch moves `generation` without an outcome, so the chain cannot reach the shown key. Commits outside the typed-operation publication (`📤️emit:285`, reserved routes, history lane) produce no outcome and rebuild; a command that should be incremental must go through it. Undo and remote stay rebuilds; a change feed is a later step, only if measurements ask.

## The change

**1. Persistent collections.** `widgets` and `synapses` become `Sequence<T>` (beside `OrderedMap`, which already clones by alias): by-id map plus rank tree, clone O(1), get/insert/remove O(log n). Wire form stays an array.

**2. `FlowGraph` = projection of one snapshot**, persistent itself, so overlays and jobs clone it in O(1):

```
GraphKey  { generation, content_revision }
FlowGraph { key, document, wires_in, wires_out, topo_rank, cycle_set, id_serials, names,
            node_rects, unserved_kinds, neurons }
FlowGraph::apply(&[FlowMutation]) -> FlowDelta { added, changed, removed, wires, moved, seeds }
FlowGraph::build(&snapshot)        // stepped
EvalState { key, channels, pending by rank, status counts }   step(budget) -> FlowEvalDelta
```

**3. Several contexts per document**, each a `(FlowGraph, EvalState)`:

| context | how it is obtained |
|---|---|
|committed|the advance rule above|
|scrub, typing, gumball overlay|committed graph clone + the overlay leaves (known base, so certain; covers the widgets and wires a gumball splice adds)|
|generate, per generation id|committed graph + a seed layer (generation values, variable seeds through a key index); no document clone|
|time travel preview|derived snapshot, unknown relation: built once per revision|
|viewer|own instance and graph; never authors, so every change rebuilds|

All share one content-addressed cache. Today generate and edit share one 3D session (`G3/✏️editor/🧿️commands-and-instance-operation-owner:14`) and both capture the baseline (`H/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json:233`), which per-context state removes.

**4. Evaluation and cache.** Dirty = changed, added, seeded and re-wired nodes, closed over `wires_out`, run by `topo_rank`. A mark is cleared **only when an output for the node's current input hash is stored**; a late answer is cached and settles nothing; cancel and fault keep `pending`. Epoch/sweep (steps `:125,142,148`) is replaced by: references from every context and its last converged output, a byte-bounded LRU for the rest. Mesh and handle retention is the union over contexts and the shown picture. So A→B→A and undo recompute no B-rep and drop no shown mesh. A rebuild of a graph keeps the `EvalState` cache: it rescans hashes (O(n)) but dispatches only misses. Non-graph inputs have own rules: LOD re-tessellates previewed handles only, show mode, camera, selection and hover evaluate nothing, a contribution change dirties all (stepped).

**5. Isolation.** A job holds the graph, key and context it started with; `apply` makes a new value and never mutates under it. `EvalState` outlives run restart and cancel. Preview ids are read from the graph at proof time.

**6. Authoring.** `FlowGraph::apply` removes a deleted widget's wires through the same function as the store's diff, so the indexes keep no ghosts. Plans work on one **level** (document or cluster body) and return leaves, applied to a scratch clone as they accumulate. `FlowAuthoringPlan` (`H/✏️host-authoring/🧭️domain-plans:10-68`) covers connect, disconnect, remove, add, insert port, reorganise; D3b lists every other row (`306`, `310`, 2D `b7`: duplicate, paste, group/explode, moved wire ends, rename, cluster-inner rows, connected add with placement, gumball splice, mesh edits, cut) with its plan. Host authoring, `GraphEditor` and the host history (`⏪️undo-redo-history:125-155`) go only when that list is empty.

**7. Concurrent edits.** 2D replay already refuses cycles and cascades wire deletion (`G/🧬️schema/🧬️mutations/{🔗️connect-synapse,🗑️delete-widget}/🔺️diff`); 3D does neither: port both in D2. The graph stays total for loaded documents: cycle members leave the order and report an error (en/de), dangling wires are inert and revive, two wires on one single input resolve as the full build does (wire rank), duplicate ids are resolved in the codec ("first stays", `H/🔌️ports:6`) with a notice.

**8. Memory and publication.** One instance owner holds the contexts; all but committed are evicted least recently used under a byte bound and retired stepwise; no `HashMap` order reaches leaves or wire output. Graph window, status, evaluation text, topology and scene patch by node id from the deltas (on `c-2`, `406`, `408`).

**Affected:** 2D and 3D editors and viewers; flow artifact editor (`✳️any/✏️editor/🗃️direct-store-emit-and-work:81`); playbook procedural extension (`👁️preview-and-params-body:24,95`). Other editors: nothing forced; they gain at `:422` only by adopting `Sequence`.

## Stack D (on applied B and C; D1 and D2 ship alone)

| step | content | 3D work |
|---|---|---|
|D0|work counter and law, red; grows `document_work()`; today's numbers on the retained path|fixture shapes below; rows: generate tick, gumball sample, scrub, remote leaf, interior undo, LOD, selected-component command|
|D1|`Sequence<T>` with resumable cursor, stepped retirement, all derives (alias, retained clone, retirement, JSON, pack, DSL record, native receive); model tests against `Vec` and `im`|law: retiring a superseded snapshot costs O(changed)|
|D2|a) source trait (ordered iteration with key cursor, get by id, root identity) instead of slices; b) move readers; c) change the field type, keyed diffs and apply, 3D replay rules. Each compiles alone; host still works, commit becomes O(changed)|widget and synapse deltas, inverses, central apply, store preparation, transforms, selection, panels, exports, `generation_host_snapshot_for`, codec duplicate rule|
|D3|`ArtifactCommitOutcome` (plugin SDK, its own patch first); `FlowGraph`, indexes, stepped build, advance rule; `petgraph` oracle|cycle, dangling, duplicate fixtures (two replicas); cluster levels; rects; unserved counts|
|D3b|authoring inventory and plans|every `306`/`310` row, gumball splice, mesh edits, connected add, cut/paste|
|D4|commands on plans; delete host authoring|move all `with_host` users; replace the selected-component probe host (`G3/✏️editor/🪟️artifact-editor-impl:322`) by an `EvalState` query|
|D5|incremental evaluation, contexts, cache|port the **retained** path (`prepare_preview_evaluation`, publication, `preview_status`, run job proof); mesh retention; dependency JSON from `wires_in`; cancel/fault/stale laws; delete `host_with_session`, `TreeSnapshot` baseline|
|D6|per-node publication; largest 3D item, own sub-steps (schema, guest, TS host). `interaction_topology` returns an owned value memoised per generation (`…/🧭️interaction:153-171`): change the trait to take patches|`eval_json` and status JSON, graph scene evaluation, interaction topology, preview/artifact/inspection bodies, preview ids, export sources|
|D7|reorganise, import as stepped jobs|invalidate-all and re-tessellation too|

## The law

Counter `graph_work { visited, copied, evaluation_rows, bytes_encoded_or_parsed, scene_records, rebuilds }`, scoped per session, counted in `Sequence`, the indexes, `EvalState`, the evaluation and status encoders and parsers, and the scene emitters. Schema first (`graph_work`, fixture, `FlowDelta`, `FlowEvalDelta`), same fixture in the TS twin; `petgraph` and `im` stay dev-only.

Fixture: a fixed affected chain of 3 nodes, at **6, 32 and 200** nodes, padded three ways: unrelated **previewed** chains, a long chain upstream of the edit, one wide fan-in. Plus a memory row at 200 previewed nodes. Counted, never timed.

| row | required |
|---|---|
|own add, remove, connect, disconnect, typed parameter, move; scrub and gumball sample; the following tick; no-op poll|all counters equal at 6/32/200, `rebuilds = 0`; same graph and channels as a full build|
|**own command rejected, then one remote batch with the same records plus one more change**|`rebuilds = 1`; graph equals a full build. The fixture also runs the rule without outcomes (`generation + 1` and leaves present) as a mutant and must see its graph differ|
|scrub release, net ops equal the release op|advance, `rebuilds = 0`|
|multi-value press whose net ops differ from the release call's; typing run ended by a foreign command|digest mismatch, `rebuilds = 1`, graph equals a full build|
|two users delete the same node, or disconnect the same wire|loser refused, `rebuilds = 1`, equals a full build|
|render with a provisional or time-travel snapshot|graph, key and pending unchanged|
|store replaced, then a command whose generation collides with the old chain|chain empty, `rebuilds = 1`|
|command issued during a rebuild|waits, then decides on the new graph; cancel leaves no half graph|
|delete a connected node|indexes equal a full build (no ghost wire)|
|generate-mode command between two graph edits|chain unbroken, `rebuilds = 0`|
|**own command, remote change, own command**|`rebuilds = 1`; graph equals a full build of the same snapshot; same when the remote batch lands between read and commit, and when the own command is rejected|
|undo, redo, checkout, reopen|`rebuilds = 1`, zero extension calls for already cached inputs, graph equals a full build|
|cancel then resume; fault then resume; edit during an in-flight answer|no node clean with a stale output|
|generation A→B→A|zero extension calls; shown meshes stay live|

The law is per patch: a row turns green at D4, D5 or D6 and **stays red while any O(n) item of that path is left**. Bounded exceptions, pinned by their own rows: rebuild, load, import, export (O(n), stepped); reorganise (one visit per node and wire per pass); connect (affected rank region); extension dependency JSON (upstream cone, not n); cluster edit (body size, inner neurons counted); undo/redo also fold the whole log (`fold_live_log`), O(history), outside this law. Persistent-tree inner nodes are not records, so time is O(log n) per record.

## Open questions

1. Are all graph-reading commands retained routes (2D one-shot emissions included)? Not traced. Is `encode_op` byte-stable between the app's and the framework's copy of an op? Assumed; D3 pins it.
2. Is rebuild on undo and remote edits acceptable at 200 nodes? Measure in D5 before adding any notification.
3. Reorganise: whole graph (kept) or connected component (behaviour change)?
4. Byte bound for cache and contexts; wasm memory not measured.
5. Do the retained clone and fold paths alias a `Sequence`? Not traced; D2c must.
6. Retirement cost of `Sequence` under the fail-closed owned-value rules: D1 gate.
