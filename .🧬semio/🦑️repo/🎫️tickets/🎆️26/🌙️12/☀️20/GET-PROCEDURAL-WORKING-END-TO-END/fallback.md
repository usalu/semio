# Fallback proof-of-concept site from compiled binaries (27 Dec)

Site: `🗑️generated/site-fallback` (site-graft + worker gate + tick retry). Rebuild: `./fallback-make.sh`. Boot: `./fallback-boot.sh 🗑️generated/site-fallback <steps.json> <log>`. Screenshots and logs: `🗑️generated/graft`.

## Verdict

Usable with caveats. 2D and 3D compute the Demo and draw the preview, no page errors and no guest death over 2 minutes and more.

| Check | 2D | 3D |
|---|---|---|
| computed and drawn | yes (`trace-2d.png`) | yes (`fb-3d-135.png`) |
| slider change reaches the preview | yes, often only after one more gesture | yes, after one more gesture (`fb-3s-60.png` stalled, `fb-3s-120.png` updated) |
| 2 minutes without page errors | yes (`fb-2d-160`) | yes (`fb-3d-135`) |

Caveats seen:
- After a slider move the chain can stop at "Computing 2 of 4" (2D) / "6/7" (3D) with no crossing and no error; another click or slider move finishes it. Effects `flowEvalTick` are emitted and no command page follows. Cause not established.
- `interactive-job.command-unmeasurable` red notice on 2D boot; `interactive-job.worker-continuation` refusals in 3D after a node selection.
- After a redraw in 2D the preview camera is at 1:1 (small rectangle), "Zoom to fit" did not enlarge it in the scripted runs.
- 3D stays at "Computing 7/8".

`site-trial-release` (older core), 2D: outline drawn, guest dies at 36.6 s (`original scrub host requires its actual tag, resident address and receiving caller`); slider not testable.

## The host change

`fallback-gate.py`:
1. Shard worker: per actor, a command (first page until a turn result that is neither `more-work` nor `command-pending`) and an extension reply (`completed` event, same criterion) are never in progress together; replies also wait for replies. Holding the request deadlocks (the host runs one turn of an actor at a time), so the worker answers with an empty turn, forces `more-work`, and injects the kept event or page into a later empty turn, in arrival order. A released command's ingress status is replayed until the next page. Multi-page commands pass through. All deferrals in the runs were released, waits under 1 s.
2. Shell bundle: a refused `flowEval*` dispatch (`stale immutable document root`, `before any capacity was measured`) is repeated, at most 12 times, 250 ms apart. It did not remove the slider stall.

Source places (not changed): `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts` (before `enterActorTurn` at line 117, settle after each `actor.api.poll` at 132, 166, 250); `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts:138` (retry).

## 3D "Computing 7/8"

Sources in `~/.l/3f08/release27`; `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

Observed (instrumented worker, `trace-3d.log`, period about 0.65 s): `toolRunStart(previewEval)` -> `flowEvalTick(procedural-preview)` -> `flowEvalTick(generation3d-generate-preview)` -> run settles successfully ("7 nodes evaluated, 5 meshes tessellated", panel then offers Start and Dismiss, so the run is finalized; the app dispatches no `toolRunFinalize`) -> a few turns later `pending_effects` dispatches `toolRunStart` again. No evaluation happens in the repeats. So `preview_eval_run_effects` (`G/🧵️preview-eval/⏯️tool-run/🦀️.rs:434`, start arm at line 489) sees a finished run and `owed || restart_owed`.

Inference, not proven: the debt comes from the latches being pruned.
- `…/⏯️tool-run/🦀️.rs:438-455` calls `retain_window_tick_latches` with the current roster before looking whether the roster is empty or partial.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⏱️eval-session/🔒️window-tick-latch/🦀️.rs:57`: `window_tick_owed` answers `true` for a missing latch.
So one poll with a smaller roster makes every window owe again, and a finished run is restarted.

The other candidate is `…/⏯️tool-run/🦀️.rs:466` (`link.document != document` owes all windows), if the content revision moves when a run finalizes.

Proposed fix:
1. At the top of `preview_eval_run_effects`: `if windows.is_empty() { link.document = Some(document); return Vec::new(); }`, before the retain loop (move the existing `windows.is_empty()` arm from line 461 up).
2. In the same function compute `owed` from existing latches only, and owe a genuinely new window explicitly when `roster_moved` (`note_window_tick_outcome(id, true, …)` for ids without a latch).
3. Before shipping, log at line 479 which of `roster_moved`, document stamp move or missing latch produced `owed`; write the law first: a finished run followed by polls with an empty, then the full roster must not dispatch a start.

## Afternoon of 27 Dec: what the measurements showed

| Variant (2D unless noted) | single drag drawn | rapid drags drawn / fitted | wheel camera kept | notes |
|---|---|---|---|---|
| published (13:25) | 3/10 (2/5 and 1/5) | 5/5 / 0/5 | no (drops to 1:1) | |
| C: published + zoom fix (`site-fallback-c`) | 2/10, all fitted | 5/5 / 5/5 | no (refits) | fit button works, 3D 2/2 |
| D: C + camera memory (`site-fallback-d`) | not measured separately | 4/5 then 5/5 / fitted | yes, 3 of 3 finished runs | fit button 1 worked, 1 unchanged at 393 px; 3D 2/3, third run ended with an extension failure and the old height |

Causes established: the effect owner was captured before the first saved document was mounted (patch 40); the canvas adopts the app's unplaced camera after a remount (patch 41). The 2D "8x2 shape" was the correct drawing at 1:1, missed by the first detector. Not established: the "computing" stalls of single drags, the 7/8 restart trigger. `site-trial-release` plus the rebuilt component: `graft-new-core.sh` (A plain, B with patches 40 and 41 in the bundle); the component was not rebuilt by 16:28, so neither was tested.

## Evening of 27 Dec

- Stall causes found (sources fixed, not compiled): an overtaken publication dropped a counted extension request (`stale-publication-sends.py`, `stale-publication-state-lanes.py`); receivers dropped a re-arm and giving up a failed answer dropped the debt of newer inputs (`latch-never-strands.py`, `latch-states.md`).
- Patch 42 (`shell-release-next/42-refused-evaluation-retry.patch`): passing refusals of `flowEval*` dispatches repeated 8 times with doubling waits, then a notice. Series 01-30 + 40, 41, 42 applies; node-graph and notice tests 268 pass / 9 fail as before; retry tests pass; one media-frame test in the command-dispatch file fails with and without the patch. Variant B's bundle edit logs the last refusal but shows no notice.
- D's fit button: the moved camera was not repainted; `moveCamera` now requests a frame (patch 41, `fallback-memory.py`). Measured once after the change: 389 px back to 592 px; three of four runs had no drawing to test with.
- Boot refusal "before any capacity was measured": raised in `plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs:594` when `work.extent(..)` answers `None`; nothing is measured later, so the host cannot wait for it. In 2D only `✏️editor/🧵️retained-commands/🦀️.rs:263-279` answers `None` (not a flow-eval command, or a window kind that is no preview). Which command is refused at boot is not established; candidate: the `flowEvalResolve` scene deadline dispatched 5 s after a `readScene` (the refusal follows its run). For the next capture: name command and window kind in that fault, and accept or drop an expired deadline instead of refusing it.
- Not done: the slider matrix on the coming component (no component yet); the end-to-end stale-drag law (needs the mounted harness and a compiler).
