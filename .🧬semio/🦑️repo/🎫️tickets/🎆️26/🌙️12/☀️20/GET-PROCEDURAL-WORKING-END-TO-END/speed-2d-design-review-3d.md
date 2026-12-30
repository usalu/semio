# 🔎️ 3D review of the 2D design "work per command independent of graph size"

Reviewed: `speed-2d.md`, design section (23 Dec). Static reading of the live tree and of parts of the stack B/C patches (`306`, `408`, file lists of `305`, `310`, `405`–`407`). **Nothing was built, run or measured.**

Path roots: `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`, `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `H` = `O/🌊️flow/🖥️host`, `ST` = `O/🏪️store/⚙️engine`, `P` = `O/🔌️plugin`. Line numbers: live tree.

**Verdict.** Persistent collections are right. The other three pillars do not hold as written for 3D: there is no event feed to drive `FlowGraph`, there is not one graph and one evaluation per document, and the law can pass while a 3D tick stays O(n). Objections 1–5 should change the design before D1.

## Objections, most severe first

### 1. No app receives the committed leaves; the graph cannot be "fed only by events" (answers open question 1: no)

**Failing scenario.**
- An app gets a snapshot, a revision hash and a provisional generation: `PreviewEvalDocumentStamp` (`G/🧵️preview-eval/⏯️tool-run/🦀️.rs:326`), `ArtifactPendingView` (`P/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs:30`). The editor trait has no commit or leaf hook.
- `undo` and `redo` are framework-reserved and never reach the app (doc comment at `tool-run:318-325`).
- Remote envelopes go straight into the store (`ST/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:326`). With an open local transaction the store lifts it, merges and restores it (`:327-331`).
- Interior undo, redo, remote insert and checkout do not apply inverse leaves to the head. They **replay** from the first differing position (`ST/🎞️live/…/🎞️event-sourced-history-reprojection/🦀️.rs:129`) or take a prefix snapshot (`:79`, `:160`). §5 of the design ("inverse leaves … pass through the same `apply`") is not how the store works.

So `delta.from` is never the graph's revision for these routes. The fallback rebuilds, `rebuilds = 0` fails for undo and redo, and every remote edit costs O(n) on every replica.

**Change.** Derive `FlowDelta` from **two snapshots**: the alias the graph retains and the current one. `Sequence` offers `diff(old, new)` that skips pointer-equal subtrees, then compares changed records by value (a replay allocates equal records anew). This one route serves own commands, undo, redo, remote, time travel, checkout, example switch, import and provisional overlays. No store hook, no unknown jump. `FlowMutation` stays the write model; the graph is a projection of the projection. Make `diff` part of D1 and its visits part of the law. The tree shape must be good for this: `OrderedMap` is an AVL (`🧰️framework/🔨️modules/🌱️value/🗂️ordered/🦀️.rs`), so after a rotation shared subtrees sit at other depths; a key-ordered merge walk that skips identical subtrees handles that.

### 2. A document has several graphs and several evaluations, not one

**Failing scenarios.**
- **Generate mode** evaluates a patched whole-document clone with the selected generation's values and extra seeds (`G/🧬️schema/🦀️.rs:148`, `G/✏️editor/🎮️commands/⏱️flow-eval-tick/🦀️.rs:89-94`), in the same `FlowEvalSession` and `NeuralCache` as the edit preview.
- **Provisional overlay**: every tick folds all open press and typing leaves and every open gumball gesture onto a clone (`G/✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs:303,392`; preview body `:421`). A gumball gesture **adds widgets and wires** (`gumball_splice`, `G/✏️editor/🎮️commands/🧭️transforms/🦀️.rs:443,508`). The design's overlay `widget → value` cannot express this.
- **Time travel** renders a derived snapshot; **viewer3d** has its own session and never authors.
- Today `finish_preview_tick` captures the baseline whenever converged, also for the generate source (`H/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:233`), so the two windows already displace each other. With consumed dirty sets this becomes wrong results, not only lost speed.

**Change.** Split: `FlowGraph` = a projection of **one snapshot** (committed or overlay, both `Sequence`s, moved by `diff`). `EvalState` = one per **evaluation context** (document, document+provisional, generation id), each with the revision it was computed from, sharing one content-addressed cache. Overlays are cheap derived snapshots (O(1) clone plus the folded leaves), not a second mechanism. `generation_host_snapshot_for` and `add_generation_variable_seeds` (a loop over all widgets) become a seed layer on the context.

### 3. "Per-node cache ownership" loses results, meshes and resumable jobs; dirtiness can be lost

**Failing scenarios.**
- Releasing an entry "when its node changes": generation A → B → A, undo of a slider, or generate preview beside edit preview all recompute B-rep operators over extension round trips (0.1–3 s each, estimate in `speed-3d.md`). The content hash would have hit.
- Cached outputs name geometry handles; retained meshes follow the live evaluation (`G/🧵️preview-eval/🧊️preview-geometry/🧵️session/🦀️.rs:70`). Releasing per node can drop a handle another context, the fallback picture or an export still shows.
- Today a cancelled, faulted or unfinished walk keeps its dirtiness by construction: the baseline is captured only on convergence. If `invalidate` consumes a delta, then cancel, an extension fault, or a new edit while an answer is in flight can leave a node "clean" with an old value.

**Change.** Keep the cache keyed by content, shared by all contexts, with a reference per context plus the last converged output, and a byte-bounded LRU for the rest (replacing epoch/sweep, `H/…/🧮️evaluation-steps-and-tree-building/🦀️.rs:125,142,148`). A dirty mark is cleared **only when an output for the current input hash is stored**. An answer whose hash no longer matches is cached but settles nothing. Cancel leaves `pending` intact. Add law rows: cancel then resume; fault then resume; edit during an in-flight answer; A→B→A generation switch with zero extension calls.

### 4. Concurrent authoring produces graphs the plans assume cannot exist

**Failing scenarios** (no CRDT, events replayed in one order):
- `connect-synapse` checks duplicate id and endpoint existence only (`G/🧬️schema/🧬️mutations/🔗️connect-synapse/🔺️diff/🦀️.rs`): no cycle check, no one-wire-per-input check. User 1 connects A→B, user 2 connects B→A: both apply. Pearce-Kelly has no topological order for this.
- `delete-widget` removes only the widget (`…/❌delete-widget/🔺️diff/🦀️.rs`). User 1 deletes X (wires first), user 2 meanwhile connects Y→X: a dangling wire remains.
- A loaded document with duplicate ids is cleaned today by the host (`H/🔌️ports/🦀️.rs:6`). Deleting the host removes that; a by-id map then silently keeps the last record.

**Change.** `FlowGraph` is total: cycle members form a set that evaluates to a reported error (en/de), leaves the order, and recovers when a wire goes; dangling wires are kept, inert, and revive with their endpoint; two wires on one input have a stated deterministic winner; duplicate ids are resolved in the snapshot codec ("first stays", as today) with a notice. Put all four in the D3 fixture, each produced by two replicas.

### 5. The law can be green while a 3D tick is O(n)

The counter lives in `Sequence`, the indexes and `EvalState`. 3D does graph-sized work that never passes through them:

| work per tick, refresh or command | where |
|---|---|
|`eval_json` built for all nodes, parsed again for publication, tessellation and run observation; `painted`, `converged`, `previous_converged` copies and merges|`H/…evaluation-steps…:136`; `preview-geometry/session:44,77`; `H/…eval-json…:256`|
|status JSON built and parsed per hop|`G/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs:300`|
|graph window scene evaluation re-projects tree and seeds|`H/…eval-json…:286`|
|interaction topology rebuilt for every node and port per store generation|`G/🧵️preview-eval/🦀️.rs:135`; `P/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs:153-158`|
|a host built on **every command** while mesh components are selected|`G/✏️editor/🪟️artifact-editor-impl/🦀️.rs:322`; `G/✏️editor/🎯️selection/🦀️.rs:147`|
|per extension request: upstream cone, scanning all wires per cone node|`O/🌊️flow/🧩️extensions/🕸️wasm/🔎️inference-dependency-and-evaluate-json/🦀️.rs:6`|
|preview, artifact and inspection bodies; unserved kinds; preview ids; export sources|`preview-geometry`, `G/✏️editor/📌️panels/*`, `H/🚦️eval-status/🦀️.rs:56`|

**Failing scenario.** All rows green at 6/32/200 because strings and `BTreeMap`s built once from the graph are not "records handed out"; the user still waits longer at 200 nodes. The opposite also happens: if these loops iterate `Sequence`, the tick row is red at D5 with no patch in the plan that fixes it.

**Change.** Also count evaluation rows and bytes serialised or parsed, and scene records emitted. Name an owner and a D step for each row above. The fixture padding must **preview geometry** (unpreviewed padding hides publication cost), and needs two more shapes: a long chain **upstream** of the edit (dependency JSON, order maintenance) and one wide fan-in. State separately that undo/redo also fold the whole log (`fold_live_log`), O(history), outside this law.

### 6. D4 cannot delete `GraphEditor`: the plans cover a fraction of the authoring

`FlowAuthoringPlan` has connect, disconnect, remove, add, insert port, reorganise (`H/✏️host-authoring/🧭️domain-plans/🦀️.rs`). After stack B, 3D also authors through the host: duplicate, paste, group/explode, moved wire ends, rename, insert, and every row **inside a cluster** (`306`, new `node-graph-edit/🧩️authoring`: clones the whole document, edits the copy, diffs it back), plus connected add with auto-placement (`G/✏️editor/🎮️commands/🧩️add-widget`), gumball splice, mesh-selection edits, clipboard cut and paste, and `310` cluster paste. The plans' connect also checks ports and types through whole slices (`domain-plans:10-23`); "retarget to `&FlowGraph`" is a rewrite of those helpers.

**Change.** Add a step D3b that lists every authoring row (2D `b7` too) with its plan; a plan works on a **level** (`FlowGraph` of the document or of a cluster body). `306`'s "edit a copy, diff back" becomes: clone the `Sequence` (O(1)), apply plans, take `diff` from objection 1. D4 deletes only when the list is empty.

### 7. D2 is far larger than "snapshot and diffs": readers borrow slices

`FlowSnapshotSource::widgets()/synapses()` return `&[Widget]`/`&[SynapseSpec]`, and source identity is pointer plus length (`O/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧾️host/🦀️.rs:218-231`). The funded, resumable readers (evaluation source, publication, preview status, `FlowSourceReadOwner` used by connected add) index into those slices. The two snapshot types are named in 276 files. `generation_host_snapshot_for` uses `iter_mut`.

**Change.** D2 starts with a new source trait (ordered iteration with a resumable key cursor, get by id, identity = root pointers), then moves readers, then changes the field type. `Sequence` needs alias, retained-clone, retirement, canonical JSON, pack, DSL-record and native-receive derives before D2 compiles (open question 7 is a D1 gate, not a later cost). Commit, `PartialEq` and retirement of a displaced root must stop at shared nodes; add a law that retiring a superseded snapshot costs O(changed).

### 8. Retained jobs and a graph that changes under them

**Failing scenarios.**
- `MountedPreviewTick` keeps its host across funded turns (`G/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs:23-130`), so today it finishes on a private copy. A walk over a shared mutable `FlowGraph` sees `apply` between two turns: freed neurons, stale order.
- `PreviewEvalRunJob` captures `preview_widget_ids` at start (`G/🧵️preview-eval/⏯️tool-run/🦀️.rs:505-560`). If the run stops restarting on every document move, a previewed node added mid-run is never proved.
- Export reads snapshot and evaluation over many turns.

**Change.** State the isolation rule: a job holds the `Sequence` aliases, delta revision and context it started with; the graph's indexes are persistent too, **or** `apply` is deferred while a walk holds them and the walk is cancelled within one bounded step. `EvalState` outlives run restart and cancel. Preview ids come from the graph at proof time.

### 9. Remaining blocking O(n) paths

"Rebuilt once" on load or jump, "registry change dirties all", a replay-sized `diff`, the first topology and the first evaluation must be stepped with progress and cancel from D3 on (CLAUDE.md), not only in D7. Also, evaluation inputs that are **not** graph events need their own cone rule: LOD/tolerance (`405` level command: re-tessellate previewed handles only), show mode, camera (`update-camera` moves the content revision, so today it re-owes every preview), selection and hover, contributions.

### 10. Memory and wasm

Each instance would retain graph, indexes (`wires_in/out`, `topo_rank`, names, rects), one `EvalState` per context and the channels, on top of prefix snapshots and four eval-text copies. **Change:** one graph per instance in the instance operation owner (answers question 4 for 3D: `Generation3dInstanceOperationOwner`), all retired stepwise on close (fail-closed roots panic on drop); contexts other than document are evicted least recently used under a byte bound; no `HashMap` iteration order may reach leaves or wire output; nothing may depend on threads or clocks. Add a memory row at 200 previewed nodes.

### 11. Clusters

A cluster body is one record, so "visited/copied records" cannot see it, while `306` clones the whole body and `LevelRecorder` forces a full walk when an open level is not yet recorded (`H/…evaluation-steps…`, `unrecorded`). **Change:** count inner neurons as records, or state clusters as an exception with its own bound in the fixture (question 6: by body size is acceptable if counted).

### 12. Project rules

- Schema first: `FlowDelta`, `FlowEvalDelta`, `graph_work` and the law fixture need schemas, and the TS twin must run the same fixture.
- Third-party oracles (`petgraph`, `im`) stay dev-only and behind the testkit.
- A global work counter is shared by parallel tests; scope it per session.
- Keeping stepped, cancellable behaviour is judged on the **retained** path the editor uses, not the cold helpers (`generation3d-next/STATUS.md`); D5 must port `prepare_preview_evaluation`, the publication work and `preview_status`, not only `tick_cold*`.

## What 3D must do per step

| step | 3D work |
|---|---|
|D0|Fixture with previewed padding, upstream chain, fan-in; rows for generate tick, gumball stream sample, provisional scrub, remote leaf, interior undo, LOD change, selected-component command; record today's numbers for the retained path.|
|D1|Require `diff`, resumable cursor, stepped retirement, all derives; law for diff across AVL rotations.|
|D2|`Generation3dWidgetsDelta`/`SynapsesDelta` `commit_onto`, inverses, `central_apply`, mutation `diff` lookups (`widget_index`, `synapse_index`), store preparation, transforms, selection, panels, exports, `generation_host_snapshot_for`. Duplicate-id rule in the codec.|
|D3|Cycle/dangling/duplicate fixtures; cluster levels; rects for auto-placement; topology and unserved-kind counts as maintained indexes; stepped build.|
|D3b (new)|Plans for every `306`/`310` row, gumball splice, mesh edits, connected add, cut/paste.|
|D4|Move `with_host` users (node-graph edit, add, reorganise, transforms, mesh selection); replace the selected-component probe host with an `EvalState` query.|
|D5|Contexts (edit, provisional, per generation, viewer3d); shared content cache and mesh retention; extension dependency JSON from `wires_in`; cancel/fault/stale laws; run job proof; delete `host_with_session`, `TreeSnapshot` baseline and `compute_dirty_set` on the retained path.|
|D6|Replace the `preview_eval_text` window transient and status JSON by per-node deltas; preview scene patched by node; topology patched; rebase on `406`/`408` refresh scope. This is the largest 3D item; give it its own sub-steps (schema, guest, TS host).|
|D7|Also build, diff, invalidate-all and re-tessellation as stepped jobs.|

Order: D0–D7 all go on top of applied B and C. D1 and D2 pay off alone (objection 7 aside) and can ship before the design of D3–D5 is settled.

## Certain and guessed

**Certain (read in code):** no editor commit hook; snapshot-plus-hash delivery; replay on interior history changes; the generate, provisional and gumball overlays; baseline captured for both preview sources; epoch/sweep; no cycle check in 3D `connect-synapse` and no cascade in `delete-widget`; load dedup in the host; slice-returning source trait; the string pipeline and the call sites in the tables.

**Inferred, not run:** that two users can actually reach a cycle or dangling wire through the merge policy (the diffs allow it; I did not check conflict quarantine for this pair); that replay allocates fresh records for unchanged values; the cost of each table row (no numbers taken); the retirement cost of shared roots; that 2D `b7` has the same authoring rows as `306`.

**Not checked:** flow artifact editor and playbook extension rows of the design; the contents of `401`–`405`, `407`, `409` beyond their file names (what `405` does is taken from its name); wasm memory sizes.

# 🔁️ Second read: the revision with commit outcomes (23 Dec)

Static reading; nothing built or run. The diff alternative is not re-argued (ruled out). Extra root: `T` = `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`.

**Verdict.** The `generation + 1` rule is gone and the hole with it. The outcome is the right identity, but it does not exist yet, and as specified it proves *that the operation committed*, not *that the pending leaves are what it committed*. Where the framework rewrites the batch, the graph advances to a wrong state with no rebuild.

## The superseded rule (for the record)

The hole was wider than stated. Publication requires the exact `(generation, revision)` captured at admission (`ST/🧳️bundle/🦀️.rs:189`), so an own command that loses a race is always refused and the key shows exactly the foreign `g + 1`. Two users deleting the same node, or disconnecting the same wire, then pass a presence/absence check. Render also gets overlay or time-travel snapshots under the live key (`P/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs:104`), where a provisional value satisfies the check. `after_publish` would not have helped: it runs when the emit is handed to the mounted consumer, before any store commit (`P/🧵️retained-command/🧵️retained-command-job/🦀️.rs:660-686`).

## What exists of the claim

| claim | verified |
|---|---|
|`ArtifactCommitOutcome`, `AppOperationContext.commits`, builder on `ArtifactPendingView`|**do not exist** (no match in `P`); proposed for D3|
|commit is one batch, one `generation += 1`, returns `LaneItemReceipt`|yes: `ST/🧳️bundle/📬️commit/🦀️.rs:48,52`; batched path `ST/🧳️bundle/🦀️.rs:446-449`|
|publication has receipt, operation id, both revisions|yes: `T:240-276`. `mounted.artifact_generation`/`canonical_revision` are still the *before* values when `record_typed_operation_lane` runs (`T:263`), overwritten from `:270`|
|write it in `record_typed_operation_lane`|not inside it: it returns early on a terminal fault or a missing edit (`…/📤️emit/🦀️.rs:632`). Write in the `Published` arm, as the design says|
|poll snapshot is the committed one|yes: `projections:235`|
|operation id the app holds = the one published|yes for the retained producer (`P/🧵️retained-command/🏭️producer/🦀️.rs:32`); the reserved agent lane builds id 0 (`…/🚦️actions/🦀️.rs:575`) and commits nothing|
|render can advance the graph|**no**: `with_render_context` sets `operation: None` (`P/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs:94-99`)|

## Which commit paths write an outcome (generation3d)

| path | outcome? | pending leaves = committed batch? |
|---|---|---|
|retained routes: node-graph edit incl. `306` authoring and clipboard rows, add, remove, reorganise, mesh edits, `310` cluster paste|yes (mounted publication)|yes (inferred; no rewrite found)|
|one-shot emissions (`⌨️typed-command:560-563` → mounted operation)|yes|yes; 3D implements no `bounded_one_shot_reduce`|
|**slider scrub release**|yes|**not guaranteed**: press settlement replaces the emit's lanes with the press's net leaves (`P/🛠️tool-machine/🧵️settlement/🦀️.rs:65-72`). Ticks publish nothing|
|**typing run** (framework; 3D has no `original_typing_fold`)|yes, under the operation that *ended* the run|**no**: the emit is replaced by the run's earlier leaves (`P/🛠️tool-machine/⌨️typing/✍️edit/🦀️.rs:86`)|
|gumball release and node drag|yes|yes: the app's runner returns splice + net leaves itself (`G/✏️editor/🎮️commands/🧭️transforms/🦀️.rs:560-570`); stream ticks return an empty emit|
|generate-mode commands, camera, renames|yes|yes, but no graph leaf: they must still record pending, or the chain breaks and rebuilds|
|import with paged mutations, original picker (`T:505-512`)|yes|leaves are in pages the handler may not see (3D's import uses none that I found)|
|child-group commit (`…/🪆️child-group/🦀️.rs:185`), archive load and genesis (`T:692,797`)|no → rebuild|safe|
|framework clipboard verbs, `dispatch_emit` routes (reserved, member actions, `LoadDocument`), tool-run finalize (`P/⏯️tool-run/🧵️instance/📤️publication-and-member-refresh/🦀️.rs:32`), undo, redo, time travel, remote|no → rebuild|safe|

## New objections

**N1 (severe). The chain condition trusts `pending[operation_id]`.** Scenario: a typing run ends on another field's command; its outcome chains from `(g, R)`, pending holds that command's leaves, the store committed the run's. The graph applies the wrong leaves, adopts the alias, stays wrong until the next rebuild. The same for a scrub whose net batch holds more or other leaves than the release call returned, and for pages.
**Smallest fix:** add `operations: u32` and `digest: [u8; 32]` (over `encode_op` of the committed artifact batch, pages included) to the outcome, computed where the batch is admitted (`T:505-515`, which already encodes leaves at `:449`). The app advances only if the digest of its pending leaves matches; otherwise rebuild. No per-path knowledge, no new channel, cost O(leaves). A single-key slider release still matches (inferred), so it stays incremental. Law rows: scrub release with net = release leaf; multi-key press with net ≠ release leaf; run ended by a foreign command (framework fixture).

**N2. Render cannot advance.** Commits are on the command context and the poll only, and a render follows a commit. State that render never builds or advances: it reads the graph published by the last command step or poll, and the advance happens in the poll (committed snapshot) or a retained step using `input.snapshot`, never the provisional `overlay` (`…/🛠️preview-and-flow-eval-window-command-work/🦀️.rs:303-308`) or a preview. If render must paint the new state at once, it needs `commits` too.

**N3. Guard the chain against store replacement.** Generation restarts at 0; the revision comparison covers it only if checked on the first link too. Clear outcomes and pending when the store is replaced.

**N4. A command during a rebuild.** After a remote change the next command needs the graph (cycle test, placement) while the rebuild is stepped. Say that the retained command awaits it (3D's routes are stepped); a synchronous reduce cannot.

**N5. `apply(leaves)` must cascade as the store does.** With 2D's rules ported (§7), one `delete-widget` leaf removes wires. `FlowGraph::apply` must run the same cascade, or wire indexes keep ghosts. Law row: delete a connected node, compare with a full build.

**N6. Topology still copies O(n).** `interaction_topology` returns an owned value and the framework memoises it per store generation (`…/🧭️interaction/🦀️.rs:153-171`). D6 cannot patch it by node id without changing that trait; name the change.

## Status of the first-read objections

| # | state |
|---|---|
|1 no committed leaves|**closed for own commands** by outcomes once N1 is fixed; undo, redo, remote rebuild by decision (`rebuilds = 1`, no extension calls thanks to the cache)|
|2 several graphs and evaluations|closed (contexts)|
|3 cache ownership, lost dirtiness|closed|
|4 concurrent invalid graphs|closed (§7); see N5|
|5 law green while O(n)|closed on paper (counters, fixture shapes, D6 list); N6 remains|
|6 authoring coverage|closed (D3b)|
|7 slice readers|closed (D2 a/b/c); that each sub-step compiles alone is untested|
|8 jobs and isolation|closed (persistent graph)|
|9 blocking rebuilds, non-graph inputs|closed except N4|
|10 memory, wasm|closed except the byte bound (open question there)|
|11 clusters|closed|
|12 project rules|closed|

**Certain:** the types do not exist yet; the receipt, the exact-base check, press and typing rewrites of the emit, the missing render context, the listed routes. **Inferred:** equality of leaves on rewrite-free routes and on a single-key slider release; that a multi-key press can differ; page visibility to handlers. **Not traced:** latest-wins supersession of a queued emission; how paste verbs of the reserved lane finally commit beyond not using the mounted artifact lane.
