# Completion retirement livelock of a cancelled typed op (2026-12-01)

## What the retiring payload is
The mounted op's `completion_retirement` is `ControlledRetirement<ArtifactToolCompletion<A>>` (F0) whose cursor is `CompletionRetirement` (C1). The reported demand `copy 1193 / capacity 528 / depth 4` is not Draw's `completion::demand()` (its capacity, a `ControlledRetirement<Payload>`, cannot be smaller than the `Option<Payload>` inside it). It is `retirement_cursor_birth_demand` of `Option<DrawingCompletionPayload>` (cursor 528, source 665): C1's child `ControlledRetirement<DrawingCompletionPayload>` (F2) holds the cancelled emission (`Emit(Err(cancelled), ephemeral)`) and is at its cursor admission. The authoring effect is NOT the payload: C1's source step already moved the cell out (`retiring_strong=None`) and dropped the authoring slot, whose `NativeEncodeContinuation` only asserts on live work actions.

## Native reproduction attempt (negative)
Law `a_completion_retires_under_the_stock_turn_grant_whatever_it_holds` (`âœï¸...âœï¸editor/ðŸ“¬ï¸completion/ðŸ§ªï¸tests/ðŸ¦€ï¸.rs`, package `semio-s-artifact-draw-drawing-editor-tests-2`): a vacant, a cancelled (`Emit(Err(fault))`) and a published completion each go through `ControlledRetirement::new` and stock-grant turns (64 items, 1 MiB copy, 16 MiB capacity, 24 MiB release, depth 64, body = grant copy) and every turn must make progress until terminal-empty. retire-1: PASSES. So C1 -> F2 -> Draw cursor chain retires with the observed grant; the stall is specific to the mounted harness (cx effect admission / source turn / authoring-bearing cell), not to the payload cursor ladder. The authoring-installed variant needs a real cancellation lease (mounted-owned-child driver), which is not reproducible in a small crate; not added.

## Why it livelocks (the silent zero-work exits)
Three places turn an unfunded or unadmitted step into `Progress(default)`:
1. `CompletionRetirement::close_step`: `admit_completion_retirement` returning `Ok(None)` became `Progress(default, work)`.
2. `plugin_effect_close` in `granted_retirement_step`: a refused Work quote (`with_original_effect` -> `None`) yields the idle `Progress(default)` without running the owner.
3. The outer `retire_granted_typed_operation_run` overwrote the inner exit with "lifecycle step made no progress", hiding which of the two happened (the log's `last_exit` only ever showed the outermost).

## Fix
- `CompletionRetirement::close_step` quotes the completion admission first; an unfunded quote or a zero work ceiling is `BudgetExhausted` (named wait), and a funded quote that the admission still refuses is a named `InvariantViolated` failure, never `Progress(default)`.
- The completion branch of `granted_retirement_step` records `completion retirement effect not admitted` (fuel, source-turn presence) when the effect never ran, or `completion retirement step made no progress` with the next demand.
- `note_retire_exit` keeps the innermost cause per attempt (`or_insert`), cleared at the start of each pump iteration (`clear_retire_exit`), so `last_exit` names the real exit.
Whether exit 2 is the browser stall is NOT proven; the next probe's `last_exit` will say so.

## Results
- retire-1 (before the fix, law only): 1 passed.
- retire-2 (with fix): see below.
