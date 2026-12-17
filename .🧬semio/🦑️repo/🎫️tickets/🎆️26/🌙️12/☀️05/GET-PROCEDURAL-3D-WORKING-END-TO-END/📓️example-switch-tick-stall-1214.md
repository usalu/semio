# 🪤️ A Refused Evaluate Answer Strands Its Window Latch After an Example Switch (2026-12-14)

## What the log does and does not show

`🗑️generated/example-switch-diag.log` ends at worker clock 23.37 s, mid-run. The switch (`setActiveExample`, op 450) is at 9.5 s and the script watches for 20 s, so the capture is cut about 6 s before the end of the observation window.

Timeline of the typed operations (worker clock, seconds):

| op | kind | span |
|---|---|---|
| 450 | setActiveExample | 9.5 |
| 640 | flowEvalRelease | 11.56 |
| 641, 705, 706, 832, 896 | flowEvalTick | 11.8 to 15.7 |
| 704, 768 | flowEvalResolve | 12.3 to 13.7 |
| 960, 1024 | flowTessellateCancelResolve | 15.9, 17.4 |
| 1088, 1091 | flowEvalResolve | 19.8 to 22.6, 22.9 to 23.2 |
| 1089, 1090, 1152 | flowEvalTick | 22.3 to 23.4 |

- Op 1152 is only 170 ms old at the end of the log (it starts at 23.21 s). Its `work=0` samples are one fresh tick, not a tick that spun for 15 s. The log therefore does not prove a spinning tick.
- What it does prove: the chain keeps moving hop by hop (answer, tick, answer) with multi-second extension latencies, and the run released and cancelled parked brep work at 11.56 s, 2 s after the switch. Cancel replies (`flowTessellateCancelResolve`) arrive at 15.9 s and 17.4 s.
- The stall is therefore a wedge of the window latch, not a spin: the node stays `Computing` because the window is waiting for an answer it already received. The browser capture cannot show this (no latch state is logged), so the evidence below is from the code paths, reproduced by a native law.

## Root cause

`flowEvalTick` is dispatched by the `previewEval` run job only while `FlowEvalSession::window_tick_owed(window)` holds: `unfinished && !armed && in_flight == 0`. `in_flight` is incremented by `note_window_extensions_in_flight` when a tick parks extension invocations, and decremented only by `settle_window_extension`, which is called in exactly two places:

- `FlowEvaluationReplyReceiver::step` phase 12 (`📥️evaluation/🦀️.rs`), after an evaluate envelope was decoded.
- `FlowPreviewLedgerFold::step` phase 4 (`📥️preview/🦀️.rs`), after a tessellate envelope was decoded.

An answer the extension refuses never reaches either. In generation3d `PreviewEvalReceive::receive` (`🧵️preview-eval/📥️tessellation/🦀️.rs`) takes `payload.fault` and returns `Err` before any receiver exists, so nothing settles.

The sequence that makes the extension refuse:

1. Run 1 parks a budgeted evaluate (MeshBox). Its `done: false` answer puts `nodeHash` into `eval_progress_by_hash` (`resolve_preview_eval_cold`, receiver phases 9 to 11). The next tick therefore sends a compact resume (`begin_finish` in `⏱️tick-and-resolve`, `session.has_evaluation_progress(hash)`), not a full evaluate.
2. The example switch closes run 1 unsettled. `PreviewEvalRunJob::close_step` calls `cancel_preview_evaluation` and dispatches `evaluateCancel` and `tessellateCancel` (`release_effect`). Cancellation phase 0 takes `eval_progress_by_hash` and phase 2 resets every window latch (`in_flight = 0`, `unfinished = false`).
3. An answer that was already crossing when the cancel landed is folded afterwards. A `done: false` envelope re-inserts its `nodeHash` into the just-cleared ledger. Nothing prevents this: a late answer and the cancel are not ordered.
4. The new run owes the window (`resume_preview_evaluation` plus `note_window_tick_outcome(true)`), ticks, finds the ledger row, and sends `resume: true` for a job the extension has retired. The brep extension answers `EvaluationReply::refused(…, "evaluation continuation has no retained owner")` (`🕸️wasm/📥️request/🦀️.rs:233`), a fault.
5. The fault answer never settles. `in_flight` stays 1, `window_tick_owed` is false, `next_preview_eval_hop` returns `Wait` for ever, and the stale ledger row would make any later tick resume the same dead job again. MeshBox stays `Computing`; Inset and Extrusion, evaluated before it, stay `Evaluated`; everything downstream stays `Queued`.

Related, same family, not fixed here:

- The `evaluateCancel` continuation (`resolve_tessellate_cancel_for`) re-issues a whole-registry cancel for as long as the extension answers `pending: true`. Each poll cancels every evaluation registered since, including the new run's parked MeshBox job, which is exactly what makes step 4 likely. The poll should stop once the session is no longer `preview_cancelled()`; the extension should offer a retire-only poll that cancels nothing new.
- A refused `flowTessellateResolve` leaks `pending_tessellate_by_hash` and `in_flight` the same way.

## Fix

- `FlowEvalSession::settle_refused_evaluation(window, node_hash, grant)` (`⏱️eval-session/🔒️window-tick-latch/🦀️.rs`): decrements `in_flight`, retires the partial ledger row in place (phase `Cancelled`, allocation free) and sets `unfinished`, so the run job owes the window a fresh hop.
- `has_evaluation_progress` ignores `Cancelled` rows (`🌡️baseline-tick-sync-and-eval-json`), so the owed tick sends a full evaluate instead of a resume. `preview_eval_status` does not count them as in flight (`🔭️preview-tessellation-cancellation-and-status`).
- The editor and viewer evaluate-resolve routes call it when the answer carried a fault (`✏️editor/🛠️preview-and-flow-eval-window-command-work`, `👁️viewer/🌐️flow-eval-chain-and-bounded-job-factory`); the fault is still returned to the operation unchanged.

## Law

`🧪️tests/🧫️fixtures/🪤️refused-evaluation/🔣️.json` (language-agnostic: an op list with expected latch and ledger state per step) driven by `🧪️tests/🔬️unit/🪤️refused-evaluation-settlement-laws/🦀️.rs`:

1. The full sequence above (partial answer, cancel, late partial answer, resume, refused resume): before the refusal the window is wedged (`inFlight 1`, not owed), after it `inFlight 0`, owed, and the ledger row no longer resumable.
2. A two-wide wave: refusing one answer leaves the sibling outstanding.
3. A refusal naming no ledger row only settles the window.

The cross-library check required by the repository rules does not apply: the law exercises the session state machine only, there is no third-party equivalent.

## Not verified

The browser journeys were not re-run (guest rebuild and reactivation are shared and memory heavy). That a refused resume is what the Mesh Workbench journey hits is inferred from code, not observed: the capture logs no extension fault and no latch state. The next capture should log `payload.fault` of every `flowEvalResolve` and `window_extensions_in_flight` per window.
