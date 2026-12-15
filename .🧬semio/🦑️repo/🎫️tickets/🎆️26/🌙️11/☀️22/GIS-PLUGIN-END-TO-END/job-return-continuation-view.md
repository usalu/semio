# Job Return Continuation View Test

Test: `semio_framework_job_return::original_continuation_view::continuation_view_preserves_complete_original_causes_across_return_receiving_and_insertion`
(`🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/👁️view/🧪️tests/🦀️.rs`, line 15, `assertion failed: ready`).

## Root cause

The test was stale against the current origin API. It was not the soft-quote defect and not a product bug.

- It never armed the fixture caller's return table. The current sibling test (`🧪️tests/🎟️origin`) calls `caller.admit_return_table()` before the first admit. Without it `admit_original_return_origin()` never becomes true, so `OriginalJobReturnOrigin::admit` returned `Ok(false)` for all 4096 turns.
- It admitted with plain `caller.turn(q, ..)` and no funded work scope. Admission now needs `caller.refreshed_turn(q, ..)` (pays the origin refresh) and an exact work loan sized by `cx.original_source_parent()?.loan_admission_work_demand()?`. A fixed loan of 1 unit would be the same soft-quote class (shrinks an indivisible step to nothing), so the exact quote is used.
- The test target requires feature `testkit`, so it had never run before `repo test-rust` passed it.

Hydration fold (exact receiving scopes) is a different code path. The product code in `📬️outcome/⏸️continuation/🎟️origin` is correct, as proven by its own passing test.

## Changes (tests only, no product change)

- `👁️view/🧪️tests/🦀️.rs`: `caller.admit_return_table()`; admit via `refreshed_turn` plus exact `loan_admission_work_demand` quote; body and receive turns via `refreshed_turn`.
- `🎟️origin/🔔️acknowledge/🧪️tests/🦀️.rs`: same stale admission pattern (same failure `assertion failed: ready` at line 10), fixed the same way.

Fixtures and vectors (`case.json`, `case.schema.json`) unchanged; expectations unchanged.

## Results

- `original-continuation-view`: 1 passed, 0 failed (was failing).
- `original-receiver-acknowledgement`: 1 passed, 0 failed (was failing).
- The package declares only these two test targets besides its library.
