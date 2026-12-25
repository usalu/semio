# 🖌️ Site version 1 in the browser: observations by the coordinator (2026-12-24, 16:09-16:16)

Page: `/private/tmp/p6/site-v1` served at 127.0.0.1:6173, desktop app browser pane (Chromium), l2 of 13:28 with worker-turn-budget, release, wasm-opt.

## Observed
1. **Demo does not open.** Slots `live=1/64`, then `live=0/64`; after about 30 s the page shows "Example Demo could not be opened: The app has not confirmed completion", console `input #2 setActiveExample refused: completion-unconfirmed`. The document stays empty, without layers.
2. **Commands commit.** Actions › Add Layer › Pixel: layer appears within 6 s, navigator updates, History shows `Create layer "Layer"`, Check In (1).
3. **Stroke 1 does not finish.** Preview stays, at the wrong place (offset, canvas corner). After 10 s no history entry, navigator empty.
4. **Stroke 2** (about 95 s later): pointerdown/up/lostpointercapture normal. At pointerup a turn with a `commandPage` (1,187 bytes, seq 76, commandCount 1) goes to the worker, then empty turns, then three `semio.typed-operation-ack.v1` messages within 200 ms. **Afterwards the navigator shows stroke 1**, at the right place. Stroke 2 is not shown, both previews stay.
5. Opening History: turns incl. `job-completed` and three more acks; no stroke in the list, Check In still (1). Several seconds later the plugin **dies**:
   `original-turn.semantic plugin.internal.prior-outcome: runtime live cleanup faulted for instance 1: a prior step outcome faulted or was cancelled [prior-outcome] (last reading: prior outcome ended: source hold retirement lost its retained reply; last progressing owner: host-crossing)`, then `actor-trapped`, `actor-instance-lost`, `a document port could not be retired: actor-poll.terminal`. Recovery card appears.

Every turn sent by the page has `budget {fuel 50000000, wallMs 100, memoryBytes 268435456, maxEffects 64, …}`.

## Inference, not proven
One cause may explain 1, 3, 4 and 5: a reply of a host crossing (retained reply) gets lost or is taken by another owner, so an operation waits until some later turn moves it on, or never ends. The command queue itself is not blocked (2). Not established: whether `worker-turn-budget` causes it (64 steps per turn could post a second crossing while the reply of the first is still retained).

## Also seen
- Empty document: no visible way to add a layer except Actions › Add Layer; status "Select a pixel layer to edit".
- One 404 while loading.

# Counter-experiment, port 6174: WORKER_TURN_STEPS = 1, otherwise the same (17:04-17:12)

1. Strokes hang here too: the preview stays at the wrong place, no history entry, "Nothing to commit", Undo changes nothing. **So the turn budget is not the (only) cause of this fault.** No plugin crash in about 3 minutes, but that is too short to acquit the budget of the crash.
2. The navigator shows the stroke at the right place; in the variant with the budget it appeared only after the next stroke.
3. Recorded messages of one stroke (time in ms after pointerup turn): commandPage turn → about 170 ms later `semio.typed-operation-page.v1` with `{"generationBefore":4,"generationAfter":5}` → ack → page `{"kind":"full"}` → ack → page `typed-operation-complete` → ack → `surface-visible` refreshes. Everything finished about 200 ms after pointerup. **The guest commits the stroke; host/page does not follow:** no history, no Check In count, hold not released, stroke gone after a reload (variant 1), while `Create layer` was listed and survived a reload.
4. Demo: with this variant one load showed a `Background` layer, after the next reload the layer list was empty for at least 40 s.

## Suspicion, not proven
Difference between "Add layer" and a stroke: a stroke edit carries the whole layer as base64 (512×512×4 = 1,048,576 bytes → about 1.4 MB), i.e. above 1 MiB and therefore the paged egress/receive path (64 KiB batches, `paged-receive-progress`, `turn-identity-work`, `document-load-caller-loan`). Demo pack: 1,049,175 bytes, also above 1 MiB. Test: a 256×256 layer (about 350 KB) commits, 512×512 does not.

## Usability
After using a panel, the key B does nothing until the canvas or a layer has been clicked.

## build session on 6174 (turn budget 1/1), about 17:10, raw

- Session 1 (no reload yet): canvas size 512→256, delete layer, add layer committed (History "Check in" 1→4) and survived a reload. "Resize image" 256 was listed as a command but changed nothing.
- After the first reload: console `input #2 setActiveExample refused: completion-unconfirmed`. From then on NOTHING commits: three strokes on a 256×256 layer (also one whose preview lies on the layer) and one Add Layer > Pixel; layer list and History unchanged.
- So the >1 MiB suspicion is refuted: 256×256 fails too, and so does Add Layer.
- The guest answers both the same way: invocation frame (~200 bytes, with `mutations` field), `generationBefore n → n+1`, `{"kind":"full"}`, `typed-operation-complete`; then surface re-renders. The paintStroke command carries gesture, layerId, surfaceId, tool, xs, ys (no phase).
- Store: IndexedDB `semio-static-store` documents 1, blobs 0; after a stroke only the 5 s heartbeat (469 bytes) to worker 0, nothing else.
- Preview offset: preview drawn about (-247, -228) screen px from the pointer.

# Third round, localhost:6174 (own origin, first visit), effects of every guest turn decoded (17:27-17:32)

**The guest never emits the stroke's edit.** All effects of the turns after one stroke (pointerup at t):
- t+0: one `commandPage` (944-948 bytes), the only command for the stroke.
- t+77: `send-message shell` partial refresh; `operation:704:4` progress record; layer selection.
- t+200..230: `typed-operation-page` `{"generationBefore":2,"generationAfter":3}`, then `{kind: full}`, then a completion record **without any history upsert**, then `typed-operation-complete`.
- **No `send-message` with target `backbone`, no large payload, nothing to the store worker** (only its periodic 426 bytes).

Same recording for "Add Layer": `send-message backbone actor://s.raster.raster1*…` with `edit-6fa5abda88b794d0…create-layer`, completion record **with** upsert (`Create layer "Layer"`, editId, mutations), document pack v1.

Further: the navigator shows only the latest stroke, the earlier one disappears with the next stroke. So the document the guest shows is base + ONE stroke: the stroke lives as a window preview (`raster_stroke_preview`, "never history") or in a replaced snapshot, not as an edit.

Correction of the suspicion above: the 1 MiB path to the page is not the cause, nothing is sent at all. Not excluded: the edit is refused or dropped inside the guest because of its size (512² layer ≈ 1.4 MB) before it reaches the outbound channel.

Ruled out by grep: `debug_assert!` with side effects on this path (144 places read by pattern). Found on the way, another fault: `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧩️session-and-topology/🦀️.rs:57` removes the token inside `debug_assert_eq!`, so a release build of the native shell never removes it.

First visit: Demo opens after about 30 s with progress; it is one empty `Background` layer (512², transparent), a poor example. Key B works only while the canvas has the focus; a click in the Layers or Inspection panel silently leaves Select Layers active.

## raster-site: observations in the page (version 1 test build, 2026-12-24, about 16:00–16:25)

Served locally by `site/serve.ts` (127.0.0.1, a fresh port = empty storage). Built-in browser, 1024×768. The document is the one the app opens by itself (history shows "Set Active Example": the Demo, one layer "Background"); no other new/empty document was tried.

Steps: load, wait until the canvas shows (20–50 s), click the canvas, press `b`, drag (300,400) → (560,400).

| Observation | Result |
| --- | --- |
| Stroke drawn during the drag and still there 10 s and 30 s after release | yes (preview only) |
| History entry for the stroke, Undo, Redo | none; History says "Nothing to commit"; Cmd+Z / Ctrl+Z / panel Undo do nothing |
| First stroke and every later one | all the same |
| After reload | strokes gone, document itself stored |
| Another edit: Inspection → Duplicate Layer | **commits**: history "Create layer 'Background copy'", "Check In (1)", still there after a reload |
| Catalogue entry "pixel" (click, double click) | adds nothing (may be drag-only; not examined) |
| Core before `wasm-opt` (177,973,042 bytes, same bundle, port 6176) | **same**: stroke shows, no history entry |
| Page notices seen | "Example Demo could not be opened: The app has not confirmed completion. Check the result before trying again." (once, port 6173, after several reloads); "A change the program requested was not applied because its window changed meanwhile." (port 6176, at load); "Unsaved: The folder changed outside this app" (before the large import crashed) |
| Console errors during strokes | none |

So ordinary commands get through; the queue and the store are not blocked in general. `wasm-opt` is not the cause.

Guest trace (`SEMIO_RUNTIME_DIAGNOSTICS=1`, port 6173), repeated with a rising `units` counter:

`[TRACE] typed-operation silent units=1024 instance=1 gate=none … table states [3,3,3,2,2,2,2,0,…] free 25 stage None borrowed None … op 448 'paintStroke' Worker page=false/false s=false rej=true/true cancel=false term=false sem=false out=false res=false fc=false prod=false ref=none wait=None retire_blocker=the operation is not retiring yet holders=[last_exit=[none] worker=[none] retiring_strong=None retiring_untouched=None retiring_demand=None completion_strong=Some(2) own=true retiring_own=false job_request=false refused_job=true refused_pending=true session=false producer_retirement=false foreign_aliases=1] | command idle=true …`

Not seen in the (small) console buffer: `original publication receipt`, `producer-unfunded`, `publication-stalled`, `guest-panic`, `unreturned`, `pending worker`, `admission-capacity`, `session capacity`, `genuine admitting source`. Absence is weak evidence: the buffer keeps only the last few hundred lines. Whether op 448 was the first stroke after the load is not certain.

Whether the page's dispatch promise resolves, rejects or stays open: **not observed** (no shell-side line found, no error text in the editor).

Difference to last night's development page (where brush, undo and redo worked): older source, dev profile, server, no `worker-turn-budget`. Test b (this shell against last night's) was not run.

Also: packed site 247 MB (~150 MB of it unrelated demo assets); time until the editor is usable about 20–30 s locally, about 50 s with diagnostics on.

## build session, variant 2 on 127.0.0.1:6177 (both patches, normal turn budget), ~18:10

Fresh storage, 512² demo layer, brush, two strokes, about 45 s: no history entry, "Check in" empty, both previews stay. No crash or fault in the console in that time (too short to judge the crash). Preview closer to the pointer than on 6174, still offset.

# Variant 2, port 6177: host-crossing patch + ordinary transaction publication + turn budget (18:13-18:18)

1. Strokes still do not reach the document: no `backbone` effect, no history row. **The store path for transactions (`advance_original_commit`) is not the cause**; the experiment patch can be dropped.
2. No plugin crash in about 5 minutes and three strokes (variant 1, budget without the patch, died after about 3). Supports the host-crossing patch, does not prove it.
3. **The generation page of a stroke is lane 13 = WindowTransient, not lane 0 = Artifact.** Header of the page after the magic: instance 1, operation 1024, generation 6, sequence 0, 1, lane 13. Then lane 8 `{"kind":"full"}`, lane 10 terminal. No page of lane 0 and none of the config lane. This corrects the coordinator's message that the counter is the document's.
4. The command, complete argument names: `address{commandId "paint:1798132477848:3", owner}`, `gesture`, `layerId "background"`, `surfaceId`, `tool "brush"`, `xs` (4 values), `ys` (4 values). **No `phase`, no `reason`** → `GesturePhase::Once`.
5. So the outcome has a window transient, but neither the document mutation nor `config_mutations = used_color`. In stage 18 both hang on `has_doc` (phase Once/Commit) and non-empty rows. Either the work does not end through stage 18 with `has_doc`, or emit and ephemeral part are separated between `completion.complete(Ok(emit), ephemeral)` and `📬️typed-operation-unit` (document branch from line ~524 on).

Between two strokes the window generation rises by 2 (1→2, 3→4, 5→6): something else writes the window transient once per stroke as well.

# Variant 3 with traces, port 6178 (18:55-19:05): the place is found

One stroke, op 1472, gesture `paint:1798134682536:1`:
- `stroke-work`: stage 4 phase Once, 4 points → 5 → 9 operation=true → 14 has_doc=true transaction=true → 18 has_doc=true. **The work is right.**
- `command-publish`: `artifact=1 window_transient=1 transaction=true phase=Commit`. **The emit leaves the command complete** (config=0).
- first `unit-entry` for op 1472: `artifact=0 … window_transient=1 … transaction=false`, `fault=false`. **Document mutation and transaction are gone before the publication unit reads the emit for the first time.**
- Add Layer (op 896): `command-publish artifact=1` → first `unit-entry artifact=1`. Fine.

Between the two lies only `settle_tool_operation` (`🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs`), called from `📬️typed-operation-unit` while `tool_stage != Complete`. Its Scrub branch admits `OriginalPressSettlement` (`🛠️tool-machine/🧵️settlement/🦀️.rs`): lane drain pops all mutations out of the emit (line 65), and only `ToolStep::Committed` puts them back together with the transaction (70-72). Any other result leaves an emit without document part, without a fault and without a message.

Not established: which stage the operation is in (`operation_tag`: Scrub, Typing or none), what the tool machine answers for this press, and why.

Also seen: `paintStroke` with `Abort(Retired)`/`Abort(Blur)` and gesture None runs as a full command on every tool change and every opening of a panel, although no stroke is open. Each writes the window transient (explains the extra generation per stroke). Candidate for the reason: such an abort ends a press that the next stroke then runs into.

## build session, variant 3 trace (127.0.0.1:6178), about 18:52

One stroke (op 640). stroke-work stage 14/18: has_doc=true operation=true transaction=true. command-publish op=1 artifact=1 pages=false config=0 window_transient=Some(1) transaction=true phase=Commit. unit-entry/unit-document op=640 paintStroke: artifact=0 pages=false transaction=false fault=false (window_transient=1, then 0). No unit line has artifact=1. No history entry. => The document edit is dropped between the command job publish and the typed-operation unit.

# ✅️ Cause confirmed in the browser (port 6178, 19:02-19:04)

raster-colour and raster-geometry found it independently by reading: `gesture` is the framework's reserved scrub argument; every action that carries it without `commit: true` is a scrub tick, whose document part is held back. Raster's `paintStroke` calls its stroke id `gesture`.

Check: in a test copy of the site only the released stroke's payload got `commit: true` (one place in the bundle, component unchanged). Result: `unit-entry verb=paintStroke artifact=1 transaction=true`; history rows "Brush stroke of 4 points on layer …" for both strokes; Check In (3); navigator shows both strokes in the right place; ⌘Z removes exactly the last one.

Still wrong in the same run: the canvas keeps the previews (offset, `preview-transform-css-on-l2n.patch`), also after undo; after a reload "Example Demo could not be opened: The app has not confirmed completion", although a document exists.

## Confirmation of the cause (build session, 6178, about 19:00)

With `gesture` (and commit) removed from the released paintStroke payload in the served bundle (file restored afterwards): the stroke committed. History "Brush stroke of 4 points", Check in [2]; after a reload the stroke, the history entry and the navigator thumbnail are there, at the pointer position (only the live preview is offset). Undo after the reload had no visible effect (button and Cmd+Z, 30 s); not tested within the same session.
