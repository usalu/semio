# 🖌️ Site: strokes show, undo does nothing, "Nothing to commit" (raster-colour, by reading `/private/tmp/p6/app`, 2026-12-24)

Nothing here was run. raster-site's observation file did not exist yet when this was written.

## Read, and therefore known
- The canvas preview is local: `Paint2dHost/✍️editing/🟦️.tsx` draws the held stroke and then calls `dispatch("paintStroke", …)` (`dispatchEdit`, ~line 727; stream ticks ~line 443). Seeing strokes says nothing about the guest.
- A rejected or refused dispatch is shown (`setError`, refused/superseded texts). Silence means the promise is still open, or it resolved and nothing was published.
- `static-site-shell-on-l2.patch` changes the sync tab, a command lock and auto check-in. None of its hunks gates a canvas dispatch, and I found no writability test on the way in `Paint2dHost`. Suspicion b is **not supported** by what I read; the shell's dispatch layer was not read in full.
- `worker-turn-budget` changes what a command's worker turn is lent and what its receipt states: `🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:62–68`: the receipt grant is `policy.worker_turn() ∩ turn remainder` (items ×64, copy ×16; capacity, release, depth as before) instead of `preparation ∩ remainder`. Each single step is still cut to `preparation`.

## Hypotheses (unproven), most likely first
**H1. The receipt is refused because its grant is now too large for what is left of the turn.**
`⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs:178–180` refuses a receipt whose `grant` exceeds the caller's **remaining** grant, unless it was posted inside a window (then the window's start grant counts, ops `typed-operations` 135/154). The drive also runs from paths outside such a window (maintenance, projection capture, `plugin-app-impl:201`); such a receipt is checked in a later turn after others have consumed. When the browser's turn offers more than `preparation` (1024 items, 1 MiB) but less than `worker_turn` (65,536 items, 16 MiB), the receipt grant is the *whole* remainder, and any earlier consumption refuses it. Before the patch the grant was the small `preparation` and passed. Result: the turn faults, the refused publication is retired, the command never publishes.
Sign: console `original publication receipt exceeds its producer or remaining caller authority` (or `… lacks its unique family …`, `… smaller than its already received effects`).
Weak point: with the self-issued grant (`🎭️actor/🎟️retained-turn/🟦️.ts:98`: 1 Mi items, 64 MiB) the sizes fit and H1 does not happen; which grant the site's poll really lends I could not establish.

**H2. The command stays "more work" and no fault is raised.**
`typed-operations:82–86`: an unfunded drive only counts toward `producer-unfunded` when `policy_offered`, i.e. the turn offered at least `preparation` on every axis. A browser turn that offers less on one axis (capacity: Raster asks 64 MiB) is never counted: silent, forever. Old code behaved the same, so this needs a second change that made the offer smaller.

**H3. Something before it in the serial queue never ends** (Demo load: `notes-demo-hydrate-stall-2026-12-24.md`, the receiver can stand silently). Ordinary commands are serial, so a stroke waits behind it; undo of nothing does nothing and History has nothing to commit. Fits the picture as well as H1. Sign: the guest logs the command as admitted and an earlier operation never reaches a terminal state.

## Decisive experiment (one constant, for raster-build)
`🏇️mounted-owner/🦀️.rs`: `WORKER_TURN_STEPS = 1` and `WORKER_TURN_COPY_STEPS = 1` give exactly the old grants. Strokes commit → H1 (or the budget in another way). They do not → the budget is out, look at H3.

## After the coordinator's browser observations (`site-stroke-not-committed-2026-12-24.md`)

**The caller is not identified.** `HoldRetirement::relay` is right only if a pending poll is re-entered in `Recover` mode. That mode comes from a resident producer action (`🏭️producer-engine` `callback_mode`). Found, but not tied to this retirement: `close_original_effect_step_at` (`🧵️job/♻️retirement/🎟️context/🦀️.rs:60`) turns `Pending` into plain progress, so a cursor driven through it would be re-entered fresh. The holds are tool-run owners (progress presentation, entity maps, provenance), so a tool run is being retired when the plugin dies.

**Worker loop.** It stops on empty progress, exhausted items, yield or the wall, **not** when the step it just took parked the operation on an outstanding reply (`original_read_parked`); the selection outside the loop does skip parked operations. The longer budget gives more room for that second step. Fixed in the patch.

**Stroke 1 waiting.** The worker pool is pumped once, after the loop, so an outcome is consumed a turn later at the earliest; that needs `has_runnable_tool_operation` to report more work, which it does not for a parked operation. A parked operation whose reply is lost or taken by another owner is woken by nothing: this matches observations 1, 3 and 4. Not proven.

**Patch `site-host-crossing-on-p6.patch`** (uncompiled, parses): (1) the loop leaves a parked operation; (2) an `unwind` error that leaves nothing outstanding clears the retirement's route, so the first error is not replaced by "lost its retained reply"; (3) the two conditions have their own messages: "entered anew while its reply is pending" or "recovered a reply it was not waiting for". **No law with a pending crossing:** I could not identify the caller, and a test written blind would not show the defect.

## Guest commits, page does not follow (after the WORKER_TURN_STEPS = 1 run)
**Not located.** Followed by reading (`/private/tmp/p6/app`):
- Guest: store `flush_outbound` sends batches into the actor backbone channel (limits are batch-sized, not 256 KiB); `poll-kernel-turn:173` drains it into `Effect::SendMessage { Backbone }` every turn.
- Page: `…📎️hub-port-and-document-backbone/🟦️.ts` `send:` posts it to the store worker, then awaits `entry.persistence.published()`. The page's local batch decoder allows 64 MiB per operation; `isShareableOperation` (262,144) only filters what goes to a hub.
- The 262,144-byte field cap in `🧵️operation-wire/📤️edit/👁️.rs` has no user outside its folder (grep): not the cause.
- `paged-receive-progress` and the 64 KiB batches are on the inbound document load; `static-data-dir` is a build define. `static-site-shell` changes the sync card, a command lock and check-in scheduling imports; no hunk touches the edit's way out.

**Deciding line:** log in that `send:` callback. No call for a stroke → lost between the guest drain and the plugin handle. A call → store worker or IndexedDB. No patch and no 1 MiB law until that is known.

## The stroke work and its publication (after the third round)
**Answers, by reading `🖌️paint-stroke/🧵️work`.** The page sends `paintStroke` with `gesture` and no `phase` for a stroke under 16 streamed samples (`Paint2dHost…/🟦️.tsx:998`), so the guest parses `Once`: `has_doc` true, stages 9–10 mint a transaction, stage 18 emits `Emit::commit_transaction(transaction, [PaintStroke])`, phase `Commit`. Window-only completion needs `Stream`/`Abort`; stage 20 (`closed == gesture`) publishes nothing at all, so a **resend of a gesture whose edit failed is answered as done**. Too many points is refused loudly. Publication: the footprint and the admission fail loudly or wait; I found no size at which an edit is dropped.
**Where native tests are blind.** The store has a second publication path for a bound document: `🧳️bundle/🦀️.rs` sends an outbound batch to `📬️commit/advance_original_commit`, which never looks at `publication.transaction`. None of the raster fill or stroke transaction laws binds a backbone (no occurrence in them), the browser always has one. "Add Layer" takes that path without a transaction and works; the stroke takes it with one. This is a narrowing, **not a proven cause**: what exactly goes wrong there I did not find.
**Experiment** `l2n-transaction-ordinary-publication-experiment.patch`: transaction batches take the ordinary publication. Strokes commit → the fault is in the original commit's handling of a transaction. Not compiled; the ordinary path may not accept the staged message of an outbound admission.
**Cheap check in the running page, no build:** the bucket fill also emits `commit_transaction`. If it too leaves no history row, this is not about strokes.
**The law to write:** the fill transaction law, with a document backbone attached before the dispatch, asserting one outbound message, one history row, undo restoring. Not written: I have not traced how the mounted fixture binds a backbone.

## raster-site's probe (version 1 build, 2026-12-24)
The command reaches the guest and stays: `op 448 'paintStroke' Worker s=false rej=true/true refused_job=true refused_pending=true`, counting silent turns. So the worker **session admission never completes** (`🏇️…/🔄️full-operation:609–615`: `rejected.admit_pending`; "rejected" is the born job still waiting for its session). This is a different picture from the third round (guest completed with a missing edit): two faults, or two builds.
- While it waits, `worker_step_is_closing` is true (`session_rejected.is_some()`), so the drive is funded by the **close** policy, not `preparation`/`worker_turn`; the demand quoted is only the session's birth capacity (`👷️job/🚪️session:16`), and `WorkerJobSessionAdmission` then walks source → admission → slot → frame → node → handoff, returning silently whenever a stage is underfunded.
- Which stage stands is not in the trace. `p6-trace-job-admission-phase.patch` adds `admission=Some(((mounted, batch), demand))` to that line (parses, not compiled).

## Second lead: document + config + window transient (l2n)
**No group publication is formed.** `📬️typed-operation-unit` publishes one store per turn, in this order: document (`:524`, `emit.has_artifact_mutations()`), config (`:554`), window config, drafts, child group, effects, then the ephemeral pops (`:609–640`). Config cannot be published while document mutations remain in the emit. A moved document root ends the operation with the `interactive-job.stale` fault (`:~195`), which is not silent.
So a painted stroke should give **two** generation pages (document, then config). If only one is seen, either the emit held no document mutation, or the document batch was consumed without a receipt page. The page header's lane tells which: document = lane 0 (`TYPED_OPERATION_LANE_ARTIFACT`); `generationBefore/After` count that lane's own store.
**Comparison:** an eraser stroke has no config mutation, so any generation page it produces is the document's.
No patch: I found no line that drops the document part.

## The two commit branches compared (l2n), and what History reads
**"Unfinished edits are hidden" does not hold.** A new (not amended) batch edit is staged with `finished_at: None` (`📬️store-owners-batch-fold-and-history:167`) and **neither** branch sets it; only the amend path does (`🧳️bundle:423`). The plugin's history code has no `finished_at` filter, and "Add Layer" goes the same way.
`advance_original_commit` and the ordinary branch both: join the local edit, insert it into `vcs.edits`, extend applied ids (log and cursor), clear redo, swap the current root, bump the generation. The ordinary branch alone records `open_transaction` (only when open, not the case here). The original commit reads no transaction field at all. Primary identity is stamped while staging (`:98`), for both.
**History rows come from the command log, not from the edits:** after a document receipt the unit calls `record_typed_operation_lane` (`📬️typed-operation-unit:~290`, body `📤️emit:638`). It returns without a row when the operation carries a terminal fault, when `edits.last()` is empty, or when `command_logged` is already set and the last row has another verb.
**Not proven:** which of these, or why no outbox message exists. `l2n-trace-record-lane.patch` prints one line there (fault, logged, last edit, last applied id, row count, open transaction); it parses and is not compiled.

## Lane 13 only: trace patch and the "second writer"
`p6-trace-stroke-three-places.patch` (sha 2c8920ca, p6 and l2n, not compiled): `stroke-work`, `command-publish`, `unit-entry`/`unit-document`. Sent to raster-build.
**Second writer of the window transient: none found.** In the raster plugin only `🖌️paint-stroke/🧵️work:122` builds a `RasterCompositeWindowTransientMutation` (the press ledger is published at render, `🧾️press-ledger:171`, not as a window write). The rise by 2 per stroke is therefore unexplained: the framework's own bookkeeping of that store (authority refresh, `📬️typed-operation-unit:~412`) or a second run of the command; the trace's `op=` shows which.
**A moved window root cannot silently drop the document part:** the work fails loudly if its sources change (`bind`), and the unit's stale gate looks at the document and window *config* roots and ends with a fault page (none was seen).
**What fits "window yes, document and settings no":** stage 18 with `has_doc` false (rows empty, hence no `used_color`). `has_doc` is set only at the end of stage 9. The trace prints it.

## ✅️ Cause (by reading, after the variant 3 trace; not yet confirmed by a run)
`gesture` is the framework's reserved scrub argument (`🔨️modules/🛠️tool-machine/🫧️scrub/🦀️.rs:8`). `🧾️typed-operations/📥️staging/⌨️typing/🏷️tag/🦀️.rs` tags every command whose arguments carry `gesture` (and no `commit: true`) as a `ScrubTick`. Before publication the unit (`📬️typed-operation-unit:147` → `settle_tool_operation`) settles a tagged emission on a press, which publishes only on commit: the document mutation, the transaction and `used_color` leave the emit, the window transient goes out. Raster's `paintStroke` calls its stroke id `gesture`. This fits the trace (`artifact=1` at command publish, `artifact=0 transaction=false` at unit entry), no history row, no outbox message, and the preview of only the latest stroke.
**Check:** send `commit: true` with the released stroke (`Paint2dHost/✍️editing/🟦️.tsx:998`). **Fix:** rename raster's argument, or tag only actions that declare scrubbing. Stream ticks and `phase: "commit"` strokes are tagged as well.

## 🔧️ Correction: `l2n-stroke-argument-press.patch`
The stroke command's argument `gesture` is renamed to `press`, the name its other painting commands already use: Rust command, schema, React and native senders, their tests. Two laws replace my earlier mounted one: the stroke dispatched **with its arguments by name** (typed dispatch passes none, which is why no test saw the fault) is one undoable edit; the command's schema declares none of `gesture`, `commit`, `abort`. Parses, not compiled, not run.
Not done: a fault for "settled without commit" (a scrub tick holds its edit by design, so that would fault every slider drag) and the gesture-less aborts (not the cause). The `dag` plugin's `node-graph-edit` also declares `gesture`: check it.
