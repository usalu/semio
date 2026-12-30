# ⏱️ Slider release to drawing: where the 8.8 s go (28 Dec)

Source: `pill-cf4-1..7` (site-c-final, all drew), `pill-2d-6` as a second point. Reproduce with `python3 -I speed-timeline.py cf4-{1,2,3,4,5,6,7}`. Reading and traces only; nothing built or changed.

## How far to trust it
- A compile was running, and the recorder polls screenshots. Absolute times are upper values; proportions are the finding.
- Time zero is the recorder's mark just before the drag, not the pointerup itself: up to about 0.3 s belongs to the drag.
- Painting is detected by screenshot polling, so it has a granularity of a few hundred ms.
- Autosave cannot be separated in these recordings.

## Timeline (median of 7, s after release)

| segment | from – to | s |
|---|---|---|
| commit of the slider value (runs beside the first tick) | 0 – 0.48 | 0.48 |
| run start, first tick, first draw call | 0 – 0.60 | 0.60 |
| `rect`: first call to result (5 rounds) | 0.60 – 3.8 | 3.18 |
| `outline`: to result (6 rounds) | 3.8 – 8.0 | 4.26 |
| scene pages and painting | 8.0 – 8.8 | about 0.75 (readScene itself about 0.4) |
| **total** | | **8.79** (7.41 – 10.90) |

## One extension round (median per call, ms)

| step | ms | kind |
|---|---|---|
| queue before draw gets it | 92 | waiting |
| draw works | **10** | computing |
| answer back to the guest (`completed`) | 37 | delivery |
| `completed` to the next tick being asked (folding the reply) | **332** | guest turns |
| tick asked to tick sent | 62 | page |
| tick sent to next extension call | 145 | guest turns |
| sum | about 680 | |

11 evaluate calls per release, about 0.68 s each. Draw computes for 0.16 s in total.

## Why a plain rectangle needs several rounds
Phases in the partial replies (`cf4-1`): `rect` input-admit, input-admit, running-no-progress, running-no-progress, done. `outline` dependency-parse, input-admit, running-no-progress, running-no-progress, then done.
- **Running announcement.** `RUNNING_PHASE = "running-no-progress"` is published at once before an operator runs (`announces`, `🎫️evaluate-request-admission-and-drive/🦀️.rs`), so every such node costs an extra full round. About 4 of the 11 rounds.
- **Admission and parsing.** The call returns while the request is still being admitted or parsed, although it allows 4096 units and 2 s. The exact cut that ends the call was not established by reading.
- **Duplicates.** `rect` gets 2 fresh calls (1 to 3 over the runs), each able to start its own resume chain.

## Waiting, computing, duplicated
- The procedural guest has a turn outstanding for 8.52 of 8.79 s. Gaps between turns total about 0.2 s, so **this is not timers**: it is about 396 serial turns (median 12 ms, p90 67 ms).
- Draw call time in total: 0.16 s. Neither side busy: 0.06 s. A turn's time includes worker messaging; guest compute and transport cannot be split from these recordings.

| turns by what they carried (`cf4`, median) | turns | s |
|---|---|---|
| empty poll (stepping mounted operations) | 121 | 4.72 |
| `message` (acknowledgements) | 87 | 1.36 |
| `surface-visible` | 68 | 0.82 |
| command page without action | 51 | 0.65 |
| `flowEvalTick` command | 27 | 0.47 |
| `completed` | 11 | 0.34 |
| `patch-ack` | 16 | 0.31 |

- Generate preview (not visible): 15 of 27 tick commands (12 to 24). Estimated cost 0.3 to 1 s; not measured separately.
- `pill-2d-6` (no compile note, older build): 45 ticks per preview and 9 calls; the queue before draw was 1.8 s.

## Existing plans

| plan and proposal | seen in these traces |
|---|---|
| `speed-3d.md` 1: many extension steps per turn | not visible as implemented: calls still return partial |
| `speed-3d.md` 3: no "running" round trips | **not implemented**; it is about a third of the rounds |
| `speed-3d.md` 5: one level = one command | not implemented: a tick per round |
| `speed-3d.md` 2: previewed closure first, 4: binary mesh lane | 3D only; no effect on 2D Demo |
| `speed-2d.md` 1: scene paging | 2 pages here, about 0.4 s; matters for large drawings |
| `speed-2d.md` 2: full refresh by default | still there as `surface-visible` turns (0.8 s upper bound) |
| `speed-2d.md` 3 to 6 and the work-per-command design | scale with graph size; not what costs time on four nodes |
| `speed-3d-decode.md`, `speed-3d-404c.md` | large meshes only |

The turn estimates in `speed-3d.md` (300 to 2000 turns per call) are outdated for these small 2D calls. Whether stack B's patches are in this build was not checked.

## Measures, ranked by seconds saved per risk

Savings are estimates from the figures above and do not add up linearly: removing rounds also shrinks what the later measures can save.

| # | measure | saves (s) | risk | needs compile |
|---|---|---|---|---|
| 1 | No round for the running announcement unless the operator is expected to be long | about 2.5 | low: the pill loses one intermediate state | draw and other flow extensions |
| 2 | Finish admission and parsing inside the same call (loop while it advances, within an interactive slice) | about 2 | medium: slice ceiling, grants | extensions |
| 3 | One call per window (`one-call-per-window-fix.py`, written) | about 0.7 to 1.4 | low; it relies on the in-flight count, which has been doubted | guest |
| 4 | Fold the reply in the delivery turn and run the next wave from it | about 0.45 per remaining round: 1 after 1 and 2, up to 4 without them | high: turn budget, mounted operations | guest |
| 5 | Generate preview only while visible, and after the edit preview | 0.3 to 1 | low to medium | guest |
| 6 | **Page only:** batch acknowledgements and `patch-ack` onto the next submit | up to about 1 (upper bound 1.7) | medium: receipt laws | no |
| 7 | **Page only:** coalesce `surface-visible` during a run | up to about 0.5 (upper bound 0.8) | low | no |

Page-only savings are upper bounds: a guest turn also advances mounted operations, so removing a turn moves some of its work into the next one.

## The targets
- **Under 1 s final:** 1 and 2 bring 11 rounds to about 2, roughly 2.5 to 3 s. Under 1 s additionally needs 4 and a faster commit (0.48 s today).
- **First change under 200 ms:** not reachable by tuning this pipeline, because the commit alone takes 0.48 s. It needs an immediate preview during the drag that does not wait for the commit and an extension round; that is a design question not covered by the existing plans.

## Status of measures 1 to 3 (28 Dec, scripts applied to release27, import27, live; nothing compiled)
- 1 and 2: `one-round-trip-fix.py` (extension SDK). A call that names no bound, or the maximum of 4096 units, now ends only on its result or after 250 ms of wall time (was: 4096 units or 2 s), and a running operator no longer replies by itself. Smaller explicit bounds still hold. A turn still hands the thread back after 8 ms, so cancel stays possible between turns.
- 3: `one-call-per-window-fix.py`, with `settle-only-computed-fix.py` as the net.
- Peers: the wire and the request are unchanged. A new extension with an old procedural, and the reverse, work (by reading). 1 and 2 arrive with each grafted extension module, 3 with the procedural module.

## Design: fold a reply in its delivery turn (measure 4)

**Why folding is its own multi-turn operation.** `FlowEvaluationReplyReceiver` owns the reply and moves it through phases: read the envelope field by field, decode the output dictionary, insert it into the neural cache, insert or replace the progress entry, retire what was displaced, release the in-flight count. Each step takes at most one item and charges every allocation and release to the turn's grant, so that a large reply (a mesh of megabytes) cannot break the interactive slice or the heap accounting. The command work calls `receiver.step` once per turn.

**What is at risk.** Overrunning the slice on large replies; the receipt-equals-heap laws; a cancel or a closing session in the middle of a fold; publication seeing a half-folded state (the count is released last, which must stay).

**Small replies at once, large ones in steps.** No size threshold is needed: in the resolve work, call `receiver.step` in a loop while it has not finished, the grant funds the step and the quiet slice (8 ms) is open. Ownership and accounting stay as they are; a small reply (the Demo's are 81 to 358 bytes) finishes in its delivery turn, a large one keeps yielding. Then let that same operation run the next wave or arm the tick, instead of waiting for the run job's next poll.

**Numbers.** `completed` to the next tick asked is 332 ms per round (median), then 62 ms to send it and 145 ms to the next call. With 2 rounds left after measures 1 and 2, the loop alone saves about 0.5 s; also running the next wave from the resolve saves about 0.4 s more.

## Design: the 0.48 s until the commit, and evaluating before it

**What the commit consists of** (6 `cf4` runs, median): 16 guest turns. Two slider command pages (779 bytes, at about 50 and 300 ms: the drag value, then the release), 5 empty polls stepping the publication (214 ms), 4 other command pages (80 ms), surface and patch acknowledgements (about 90 ms), and, already running beside it, run start, two ticks and one resolve (about 90 ms).

**Ephemeral evaluation already exists in the design.** The slider drag lane (`useGraphSliderLanes`, `createContinuousGestureLane`) sends `nodeGraphEdit` with `setSlider`, a gesture id and `commit: false` while dragging, latest value wins. The tick evaluates the committed document plus that provisional overlay (`generation2d_provisional_snapshot`), and the preview digest includes the provisional generation. This is the Grasshopper model.

**Why it shows nothing today.** One evaluation takes seconds, longer than a drag.

**Correction (28 Dec, later).** An earlier version said a provisional edit authors no mutation and so owes nothing. Wrong: `node-graph-edit` authors the leaf on every drag step and the scrub machine makes it provisional afterwards, so `owe_attached_previews_for_mutations` already marks the previews owed from the uncommitted value. Nothing to implement there.

**Proposal.**
1. While a round is in flight, keep only the newest value; on its answer evaluate that one. Never queue values.
2. Keep showing the previous drawing until the new one is ready.
3. On release, the commit reuses the cached result of the last provisional value, so the final drawing needs no second evaluation.

**Numbers.** First change = one command turn (about 50 ms) + tick to call (145 ms) + queue and draw (about 100 ms) + fold and scene read (with measure 4, about 100 ms each): roughly 0.4 to 0.5 s. **Under 200 ms is not reachable with an extension round trip and a paged scene read**; it would need the renderer to draw the shape from the answer directly, or a preview that transforms the last drawing locally.

## Page-only measures
Handed to `af493f6e9c917dca3` with sites and counts.

## Measure 4, first half: implemented (28 Dec)
`fold-in-delivery-turn-fix.py`: `FlowEvaluationReplyReceiver::step_slice` keeps stepping while the fold advances, the grant admits and 8 ms have not passed; the four resolve sites (2D and 3D) call it. Law `a_small_reply_folds_in_its_delivery_turn`. Not done: running the next wave from the resolve.
- **Worst case:** no gain, if the command driver grants a turn only what one step needs (the loop then stops after one step; behaviour as before). A step that is admitted but much slower than usual overshoots the 8 ms slice by one step. A wrong stop condition would spin inside a turn until the slice ends.

## (a) Several typed-operation pages per turn (design, not implemented)
**What the ack guarantees.** The guest holds one result page per operation and waits in `AwaitingAck`. The ack releases the exact authority behind that lane: the artifact, config, draft, presence, transient or window publication in the store, a child-group commit, a diagnostic source, or ends the operation (terminal and download). An ack with another token is ignored.

**So a window cannot simply be 4.** Store lanes must stay one at a time: each ack releases the pending publication that the next write builds on. A window is only safe for pages without authority (effect, diagnostic and output fragments), and needs that many retained page slots and tokens in the operation.

**Numbers.** About 89 `message` turns, 1.36 s per release. They follow the number of operations, so measures 1 to 3 (11 rounds down to 2 or 3) should cut them to roughly 25 turns, 0.35 s. A window of 4 could save at most three quarters of the fragment part of that: **about 0.2 s or less**. The lane mix of these pages cannot be read from the recordings.
- **Worst case:** a lost or reordered page ack leaks publication custody or applies a write out of order, which corrupts a document. Not worth it for 0.2 s. Recommendation: measure the lane mix after measures 1 to 3, then decide.

## (b) One turn per refresh, none for unchanged surfaces (design, not implemented)
**Seen.** 4477 `surface-visible` turns over the seven recordings, each with exactly one event; refreshes come in bursts of up to 7 turns. About 71 turns, 0.82 s per release; 52 of them change nothing.
1. **Unchanged surfaces:** the guest keeps per surface the body key, a digest of the view state and the document revision it rendered. On the same three it does not mark the surface dirty. Saves the render, not the crossing.
2. **One turn per refresh:** the guest takes further queued `surface-visible` events in the same turn while the slice is open. No wire change, so old and new modules still mix. Why intake stops at one event per turn has not been read yet.

**Numbers.** At most the 0.82 s; realistically 0.3 to 0.5 s with both, less after measures 1 to 3 because there are fewer refreshes.
- **Worst case:** (1) a surface that depends on something outside those three inputs stays stale until the next change: a wrong picture with no error. (2) a refresh of many surfaces overruns the slice. Do (2) first; do (1) only with a law that lists every input of a body.
