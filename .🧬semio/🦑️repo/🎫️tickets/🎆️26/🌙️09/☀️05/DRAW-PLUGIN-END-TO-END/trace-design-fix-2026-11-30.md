# Trace restart design fix (2026-11-30)

## Observed (g34)
After an image import the trace continuation lands on a fresh gesture session (the scene source identity `{instance, base, generation, revision}` moved with the import's late publication, `DrawingInstanceOperationOwner::dispatch` abandons the retained session). The previous fix re-mounted a new `TracePointerJob` (`rebase_tool` + `TracePointerJob::new_operation`) INSIDE that continuation operation. On g34 this ended in `original publication full receipt of Preparation is smaller than its already received effects (receipt copied_items 1, copied_bytes 3504, retained_capacity_bytes 2000, released_bytes 0, received ...)` and every later input was refused.

## Facts established by reading
- A continuation is NOT the press operation: each `DispatchAction canvasPointerDown` is a new typed operation (new op id, own publication, own receipts). The retained job only lives in the gesture session keyed by the first op.
- A trace job cannot survive a scene identity change at all: `TracePointerJob::validate_scene` refuses a different `PreparedSceneIdentity` ("Drawing geometry changed during the pointer query"). So a stale/lost continuation can never "continue"; the only meaningful outcomes are a named refusal or a restart from scratch.
- Restart inside the continuation (old design) made that operation do the work of a press: abandon + re-admit a gesture session (registry residue-class admission, possible inline predecessor close loans in `admit_live`), `prepare_query` for a new identity, build and retain a new job, publish new trace progress in the SAME publication window. That is the only code path where one operation's window posts more than its single Preparation receipt covers.
- Receipt accounting (`reactor/turn/.../collect_original_publication_receipts`): `receiving.posted` is everything the publication window posted into the recipient; the unique pending family receipt (`Preparation` = sum of the worker/publication unit steps) must cover it. The invariant itself is right (a receipt is the full loan of one operation; what the window posted is a part of it). A window that posts more than its own receipt is a producer that spends retained progress outside its steps, not a counting bug: refused/abandoned owners are retired through their own maintenance turns with their own receipts and are not counted against a later receipt.
- The exact `received` figures were not captured (journey truncates console text to 300 chars; the new `SEMIO_FAULT_CHARS` switch in `journey-tools-keyboard-28.mjs` lifts it) and the live capacity queue starved the probe, so the precise posted-vs-receipt delta is NOT pinned. Candidate: the inline predecessor close loan in `admit_live` plus a new session/job build in the same step.

## Design chosen
A continuation that cannot continue ENDS. It queues a FRESH trace press (`restart_trace_press`, `🧵️trace-pointer-job`) at the same pointer: no continuation identity (no generation, base revision, operation id, press point, checkpoint), so the next operation is an ordinary press with its own gesture session, job, publication and receipts. The ending operation commits nothing, retains no job (`session.trace_pointer = None`) and resets the published trace progress (`trace_pointer_generation/completed/pending = 0`), so it is an ordinary effect-only operation like any continuation step. Without a press point a stale/lost continuation still names `drawing.trace.stale-document` / `drawing.trace.job-lost`. Wrong utility, superseded generation, foreign owner and checkpoint mismatch stay named refusals. The restart is bounded by document revisions: it repeats only when the revision moves again between two presses.

`DrawingSession::rebase_tool` (only used by the old restart) is removed.

## Files
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🦀️.rs` (stale and job-lost branches call `restart_trace_press`)
- `.../🖱️canvas-pointer-down/🧵️trace-pointer-job/🦀️.rs` (`dispatch_pointer_down`, `restart_trace_press`, `queue_trace_pointer` reuse)
- `.../🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs` (`rebase_tool` removed)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs` (law `an_abandoned_trace_continuation_is_a_named_fault_not_a_silent_nothing` now asserts the restart is exactly one fresh queued press, no retained job, no published progress, and that the press handled in its own session arms; helper `assert_fresh_press`)
- `$T/journey-tools-keyboard-28.mjs` (`SEMIO_FAULT_CHARS`)

## Results
See the end of this file.

### Status at hand-off
- Native grant run 1 (`🗑️generated/trace-1.txt`, `-p semio-s-artifact-draw-drawing-editor-tests -- trace`) is still queued: the session budget (50%) is held by three older 1500 MB journey grants (pids 13771, 14373, 39314, 40-55 min old) so the 4200 MB request has waited 18+ minutes without starting. Nothing compiled or ran: the edits and the law are UNVERIFIED. The process (pid 63970) is left queued; read `trace-1.txt` when it finishes (it will compile first).
- The live server still serves the old build (no rebuild done), so the importImage row is not re-verified.
- Open: the exact posted-vs-receipt delta behind the g34 invariant is not pinned. Next step when capacity frees: rerun the row with `SEMIO_FAULT_CHARS=2000` against the old build to read `received RetainedCloneProgress {...}`; if it names `released_bytes`/extra `copied_items`, the culprit is the inline predecessor close in `DrawingInstanceOperationOwner::admit_live` (`let _ = context.with_retained_loan(..close_step..)`), which should then yield (`Ok(false)`) and leave retirement to `maintenance_step`.
