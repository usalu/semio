# One plan per unfinished run (`one-plan-1223.patch`)

Not compiled, not run, not applied. `patch -p1 --dry-run` passes on the live tree and on `~/.frz/bim-1223e` (one patch, no `-frz` variant). `rustfmt` parses every changed Rust file.

## Before

A slice built the plan in `demand` (or in the driver without a demand) and the BIM session built it again for `live`, and every following slice did both again.

## Change

- `InferenceSession` keeps the plan of an unfinished field (`Stored::plan`). `begin_update` hands it to the cursor only when the diff is **empty**; any touched path drops it, also paths outside `reads()` (`project/…`). A finished or gated run keeps none.
- The plan stays in its own order. `demand` writes a separate `order` permutation, so each run walks the same sequence as before.
- `InferenceSession::field_plan` lends the kept keys; `ModelInferenceSession::adopt` borrows them for `live` instead of building (and cloning) a second time.
- `InferenceStep` derives `RetireOwned`; `plan::take_planned` counts BIM plan builds.

Result: one plan over all slices of one input, one more per edit. Values, cancellation and sweep are unchanged.

## Contract relied on

An empty diff means the input of the last run. Carrying already relied on it for held values; now the node set does too. BIM holds it: recorded diffs are consumed in `step_cold`, unexplained changes go through `touched_between`, a lost or cancelled run resets the engine. Two field types must not share a `FIELD_ID` and both store runs (only `probe_checked` reuses it, with a non-empty diff, and stores nothing).

## Laws

- Framework: `an_unfinished_run_keeps_its_plan_until_a_diff_touches_the_input` (fixture and schema `kept-plan`; plan builds, values, kept keys; add and remove between slices). SQLite oracle in `🟦️.ts`.
- BIM: `an_unfinished_run_plans_once_over_all_its_slices_and_again_after_every_edit` (recorded add, unrecorded removal, equals a fresh inference).

Without the change the framework law fails to compile (`field_plan`) and would count one plan per slice; so would the BIM count (`take_planned` is part of the patch).

## Not covered

- Node visits are not counted: every slice still walks the plan from the start (carry per held node), and `adopt` still collects a set of borrowed keys per partial run.
- The plan of an open run now stays in memory between slices (about 200,000 steps on the large model; it was allocated and freed per slice before).
- `FieldUpdate::total` is now known before the first step of a continuation (the session reads progress only after a step).
