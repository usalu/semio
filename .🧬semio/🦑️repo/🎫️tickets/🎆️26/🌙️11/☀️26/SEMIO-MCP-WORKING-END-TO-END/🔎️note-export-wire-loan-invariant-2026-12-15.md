# Note export: "actor input differs from its retained wire loan" (2026-12-15)

## Cause (guest reactor)
`admit_input_owned` (reactor/context/call/exports) refused with InvariantViolated whenever the retained owner
`input_returned()`, or did not own the wire. `dispatch_header_step` (call/receipt) may return `Ok(None)` (yield) AFTER
`produce` already advanced the owner to returned (e.g. `publish_original_escrow` yields). The host then legitimately
retries the same admission with the same wire (`repeat`: "fresh decreasing loan of the same retained wire"). On that
retry the owner is returned, the guard fired, the turn failed, and the retained Source (owner + origin) could not be
settled: cascade "previous instance retains its original Source" and "operation dispatch cannot restart semantics or
birth a cleanup Source". Long export (81 s) means many yielded turns, hence the retry window was hit.
`advance_in_turn` already handles a returned owner (it passes no wire), so only the guard was wrong.

## Fix
- `OriginalActorInputReceiving::refuses_wire_loan(wire, cancelled)` (input/🦀️.rs): foreign wire, or a cancelled
  (cleanup) admission after the loan returned. A non-cancelled retry of the owned wire is allowed.
- exports/🦀️.rs: guard uses it.
- Test `a_retried_admission_after_the_input_returned_keeps_its_wire_loan` (semio-plugin-actor-input).

## Limits
Not reproduced end to end; reasoning from code. A retried admission whose first attempt FAILED (origin recorded,
non-cleanup) still hits the "origin.is_some()" invalid branch in dispatch_header_step; not changed.

## Rebuild
Note guest component (and any guest component embedding the reactor exports); gateway not needed for this fix.
