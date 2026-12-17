# Fix: board_fill_job_cancel_and_supersession_close_exact_mounted_owner (2026-12-11)

## Cause
- Failing assert: `session.callback_verdict().is_none()` in the `WorkerJobPoll::Terminal` arm (law file line 142).
- `callback_verdict` is minted only in `drive_step` (`job/clock-stride-and-job-protocol/drive/🦀️.rs`, in tree since commit ccac6866cc1, 2026-11-01): reset to `None` at entry, `Some` after every `job.step`. So `Some` means "a semantic callback was entered". The reactor reads it exactly so (`plugin/reactor/runtime/instances/cleanup-turns`: `pump.callback_entered = session.callback_verdict().is_some()`).
- The law (strict) says a cancelled owner enters no callback. Code contract agrees: session admission refuses cancelled contexts (`session-admission` and `authority/admission` `enter`: `should_yield() || is_cancelled()`), and the test has an `Idle` arm for exactly this.
- Leak: `WorkerJobSession::try_step_on_original_caller` (`job/worker/worker-job-session/🦀️.rs`) checked `should_yield` but not cancellation, so a cancelled owner still stepped the job, which returned its terminal Cancelled and minted a verdict. The `Terminal` arm in the test was added 2026-11-26 (l2d4 note) as a concession to this leak; l2d7 (11-29) left it as an owner decision. Not related to the Dec 9-11 carry revert, brush code or publication timing.
- An earlier draft of this fix weakened the law to "verdict is not a fault". Withdrawn: no specified behaviour makes a cancelled job record a callback sample.

## Fix (code, strict law kept)
- `try_step_on_original_caller`: after the `should_yield` gate, `if cx.is_cancelled(){cx.note_silent_gate("step:cancelled",None);return Ok(None)}`. A cancelled owner now yields `Idle` and leaves its retirement to the close path (`begin_close` / `close_step`), which the test already drives.
- Test law restored to the original strict asserts (net change in the test file: none).

## Touched files
- `🧰️framework/🔨️modules/🧵️job/👷️worker/🧵️worker-job-session/🦀️.rs`
- test file unchanged vs. HEAD: `✏️s/.../◻️2d/.../🖌️brush/🧪️tests/🔬️unit/🧱️fill-frontier-checkpoint-and-job-laws/🦀️.rs`

## Results
2026-12-11 06:26: `semio-s-artifact-puzzle-2d-connect-handles-preparation --lib` passes 56/56, including `board_fill_job_cancel_and_supersession_close_exact_mounted_owner` with the strict `callback_verdict().is_none()` law.
