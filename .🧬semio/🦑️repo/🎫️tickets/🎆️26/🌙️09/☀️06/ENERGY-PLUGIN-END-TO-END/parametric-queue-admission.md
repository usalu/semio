# Parametric queue admission

The mounted simulation-plan queue now refuses continuation at `u32::MAX` as `QueueRefusal::RoundExhausted` before emitting either event. A directly replayed exhausted `Continued` leaves the entire state unchanged. A new plan exceeding 16 runs or three settings in any run is refused as `QueueRefusal::PlanTooLarge` before `Queued` is published; applying such an oversized `Queued` also leaves state unchanged. Existing empty and busy precedence and valid plans are preserved.

The schema-backed neutral fixture is `🎛️simulation-plan/🚦️run-queue/🧪️tests/🧫️fixtures/admission-boundary.json` with its neighboring schema. The pre-change source guard assertion failed in 20270101T105529584Z-34515-x46oik. After the change AJV validation, independent JavaScript BigInt and SQLite boundary arithmetic, and Rust tree-sitter syntax passed: 3 tests and 17 assertions, run 20270101T105636643Z-35796-2k9erv. The native law in `🚦️run-queue/🧪️tests/🔬️unit/🦀️.rs` checks last-valid and exhausted continuation, direct exhausted replay, exact plan limits and unchanged queue on refusal, but it has not been compiled or run.

Narrow live source admission run 20270101T105701978Z-36244-068xwb passed: production 29154 bytes, 668 active lines, 3 files; test-inclusive 41396 bytes, 945 active lines, 5 files; both under 262144 bytes, 4000 active lines, 32 files and embedded ceilings. No native job was started.

A no-op `apply` cannot reject a whole corrupt multi-record transaction: an independent following `Requested` can still be applied after an invalid `Queued` or exhausted `Continued`. The journal owner must validate the full transaction and sequence before replay, reject non-header discard and oversized parsed plans, and propagate refusal before publication. These queue changes do not replace that required journal work.

## Registration cut

The live editor root `✏️editor/🦀️.rs` and `🎮️commands/🦀️.rs` do not mount/register parametric reducer or its five commands; the results-window parametric module is likewise unmounted. Dormant `🔁️parametric-reduce/🦀️.rs` expects missing `ChangeParametricHold`, tool owner, window state fields and command variants. Its line 186 treats `Driver::new` as a driver rather than a Result; lines 209 and 219 do not handle `take` / `advance` refusal, and lines 208 and 216 currently collapse all queue refusals to busy. A correct mount needs bilingual distinctions for round/queue identity exhaustion, plan limits and journal capacity, with no host effects on refusal.

The dormant results-window parametric module line 104 calls `journal::read(...).runs()` although read now returns Result. Its stored axes/journal/sort/selection fields and their schema, bounds, defaults and validation must be added together with registrations, active-window and hold authority, tool lifecycle, paid event publication, and actual browser/native proof. Queue limits and this source-only preflight do not make those routes executable or prove reservation.
