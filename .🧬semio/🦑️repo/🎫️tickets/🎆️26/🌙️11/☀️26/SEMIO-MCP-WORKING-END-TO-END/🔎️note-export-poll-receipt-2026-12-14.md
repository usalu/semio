# Poll input receipt changed before acknowledgment (2026-12-14)

## Cause (host side)
`GuestPoll::resume_journaled_step` (`🖥️host/🔁️poll/🦀️.rs`) re-reads the frozen Input receipt and required `input_disposition().is_some()`, i.e. InputAdmission or InputFailure only. `accept_journaled_step` had already accepted (Input, Failure) as a valid frontier: the guest answers a failed input admission with a `Failure` receipt (kind 3, written in the reactor `dispatch_actor_input_header_step` Err branch). So any guest-side failure while admitting job input (export, action_prepare, ...) was reported as "receipt changed" instead of the real failure, and the poll could not acknowledge/close.

## Fix
- `input_frontier_receipt(kind)`: admission, input failure or guest Failure; used by the resume closure.
- `accept_journaled_step` marks `failed` for `Failure{authority:None}` in Input as well as Poll, so the phase goes to Fault instead of Poll.
- Test `phase_tests::input_frontier_accepts_admission_input_failure_and_guest_failure_receipts_only` (semio-plugin-host-poll): passes.

## Instance retirement ("previous instance retains its original Source")
`discard_instance` marks the instance closing and `close_poll` returned false: the cleanup path re-ran the same resume closure and refused the Failure receipt, so the Source was never returned. Expected to be fixed by the same change (not separately reproduced; verify with flow-note-actions).

## Open
The guest still fails admitting the input; after this fix the real cause should surface instead of the receipt message.

## Round 2: "input handback requires its explicit admission disposition"
Same Failure receipt, second consumer. `acknowledge` in `🧠️interpreter/🏃️runtime/🎟️call/🧮️unit/🦀️.rs` (host-side interpreter that runs the guest, not compiled into the note WASM) required `input_disposition()`, which is None for `Failure`. Fix: `input_handback(kind)` maps `Failure{..}` to `(ready=false, input_returned=false, failed=true)`, the same shape as `InputFailure{input_returned:false}`. Test `original_unit::tests::a_guest_failure_receipt_settles_the_input_handback_as_a_failed_disposition` (semio-plugin-interpreter-runtime): passes.

## Cascade assessment
- "guest refused the poll call before framing its header": raised in the same host file when the guest Poll export returns a Refusal word. It comes from the guest, but only after a prior failed input left the instance in a refused state; expected cascade, not independently fixed.
- "instance retirement: previous instance retains its original Source": `close_poll` could not finish because retirement's input acknowledgement hit the same Failure receipt. Both fixes address it; verify with flow-note-actions on the rebuilt gateway.
- Not fixed and still unknown: why the guest fails input admission in the first place (the original Failure). Once the gateway shows the real refusal text, that is the next target.

## Rebuild
Host only (crates semio-plugin-host-poll, semio-plugin-interpreter-runtime): gateway re-stage. No note component rebuild is needed for these changes (the guest contract crate was not touched).
