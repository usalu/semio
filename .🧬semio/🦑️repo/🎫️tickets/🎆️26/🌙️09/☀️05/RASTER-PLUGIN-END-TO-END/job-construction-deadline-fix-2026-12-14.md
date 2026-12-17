# Job Construction Deadline Fix (2026-12-14)

## Root cause
`deadline_interrupted_construction_resumes_the_original_candidate` failed at cut 2 with `WorkLimit: original Source clock declined new construction`. The failure was not in the construction admission: the fixture turn first runs the Source return-table birth (`OriginalJobReturnBirth::advance`). The Source clock allowed the turn at its start, then declined mid-chain, inside `grant_construction`. The resulting `WorkLimit` error, with no effects spent, propagated as a hard turn failure instead of making the birth wait. The settled-candidate change (`settled_candidate()`, `OriginalConstructionSettlement`) is unrelated to this failure.

## Fix
`🛬️receiving/🎟️native-turn/🌱️birth/🦀️.rs`: `advance` now maps a clock-declined `WorkLimit` that spent nothing (`declined_clock`) to `OriginalJobReturnBirthTurn::ClockPending`, so the birth retries on the next turn's fresh clock. This mirrors the existing `waits()` handling.

Rejected attempts, all reverted: returning an empty grant from `grant_construction`; a construction-step catch in `original_construction_step`; changing `clock_begin` to return the recorded decision. Both temporary debug prints were removed.

## Tests
`SEMIO_LANGUAGE=en repo cargo ... test -p semio-framework-job --features semio-framework-job/testkit --no-fail-fast`
- lib: 36 passed, 0 failed, 1 ignored. This includes `deadline_interrupted_construction_resumes_the_original_candidate` and `settled_candidate_that_retains_its_binding_survives_re_entry`.
- Other targets failing, also failing with this fix reverted (probe run), so independent of it:
  - `original-close-context`: `effect_close_yields_on_a_narrowed_turn_that_cannot_fit_then_completes_on_a_wider_one`
  - `original-fixture-caller`: `..._keeps_monotonic_clock_observation_...`, `..._work_loan_preserves_...`, `..._restores_narrowed_loan_after_unwind_and_deadline`
  Not fixed: they are outside this task and need their own ticket.

## Files changed
- `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️native-turn/🌱️birth/🦀️.rs` (fix)
- `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs` (temporary debug prints added then removed; net content is the pre-existing settled-candidate change)
- Logs under `🗑️generated/` (to delete when the ticket closes).
