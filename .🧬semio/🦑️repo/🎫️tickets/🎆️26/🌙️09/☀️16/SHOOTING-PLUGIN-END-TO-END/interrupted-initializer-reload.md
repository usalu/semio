# Saved document not opened after reload (`initializer-outcome-interrupted`)

## Cause (from the code; not reproduced live)

`MountedWorkerJobSession::pump_one_for_interactive_turn` refuses a turn whose callback outspent its lent fuel or whose receipt differs from its issued authority: it returns `Err`, keeps the session checked out and offers the outcome again on the next call. `drive_initializer` (store replacement) treated any checked-out session without a recorded flag as an orphan and failed the load with `initializer-outcome-interrupted` before that next call, hiding the refusal.

Which of the two refusals happened in the browser is not known (the site logs no cause).

## Fix

- A refused turn goes back to the pump (`refused_turn_pending`).
- No job callback is entered with less than `CALLBACK_TURN_FUEL_FLOOR` (4096) fuel; the replay stops batching turns below it.
- The pump relieves the decoder stock before it records the issued grant (a relief inside the step made receipt and issued grant differ).
- New refusal `InitializerInterrupted`; it and `InitializerAdmissionRejected` set `Fault.retryable`.
- A refused turn still fails its job (existing job law); it now fails as retryable, and the shell loads again up to twice, showing the attempt, before the recovery screen. A retryable failure does not switch to an earlier copy.

## Open

- Rust not compiled or run (coordinator runs it). TypeScript: `retried-load.test.ts` 7 pass; typecheck left to the coordinator.
- Journey 11 was never run; the failure was not reproduced live.
- The browser journey 11 of `site-journey.mjs` needs a rebuilt site to prove the fix.
