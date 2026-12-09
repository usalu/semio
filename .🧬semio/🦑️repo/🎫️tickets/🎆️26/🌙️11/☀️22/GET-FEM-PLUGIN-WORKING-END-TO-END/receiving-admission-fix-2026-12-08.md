# 🔧️ Receiving admission stall: verification and fix, 2026-12-08

## Confirmed

- The stall is Source stock exhaustion by retained scope credits, not pricing. Arithmetic: a Source of 2^21 items and 2^25 copy bytes, each unquoted scope claims `min(half the turn grant, 1<<20 items / 16 MiB copy / 1<<20 work)`, and the claims halve with the remaining turn grant. After 3 to 4 claims only about 188 items and 245 KB copy are free, which matches the trace (`held_items ~2096964`, `held_copy ~33309160`, 7 claims).
- A Budget owns exactly ONE live scope slot (`OriginalReturnBudget.scope`; a second `admit_scope` is `bad()`). The other claims are credits: `adopt_original_credit` moves the scope claim into a `CreditedOutput` whose hold stays whole until the output closes (`narrow_original_credit` only runs in `ErasedToolJob::close_step`). Long-lived outputs therefore pin their full birth share.
- The binding axis is copy bytes (and items), not work. `quote_mode` clamps `need` to `fresh + have` and then reports `ready == false`, so the call returns `Ok(false)` forever.
- Refuted: hypothesis (b) (control work under-priced by the typed placement work). `with_native_receiving_adaptive_work` uses `Operation::ReceiveWithWork`, which is not typed, so `placement_work == 0` and `control_work == ORIGINAL_RETURN_SCOPE_CONTROL_WORK == 4`, exactly what `adaptive_receiving_work` assumes.

## Fix

`🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`, `adopt_original_credit`: the adopted credit is narrowed at once (`credited.narrow_credit(budget)?`). Its unspent items, copy bytes and work return to Source stock at adoption; only capacity and release stay held for the output's retirement, exactly what `close_step` already did at close. Docstring updated.

Tried and rejected: capping the birth claim (1<<12 items etc.). It broke the design contract "the quantum-one callback's first unquoted receiving call claims and charges nothing" (three existing tests: `native_receiving_uses_the_actual_current_cpu_loan_without_a_second_debit`, `actual_native_receiving_posts_the_same_source_span_once_...`, `actual_native_receiving_leaves_fuel_to_its_caller_...`), and adoption-time narrowing alone removes the hog. Removed again.

## Test

`🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/receiving-admission.rs` (registered in `📊️native-progress/🦀️.rs`): `idle_retained_credits_leave_stock_for_a_typed_quoted_receiving_call`. A Source scaled like the plugin host (2^21 items, 2^25 copy), four decoders each construct a retained payload and adopt its credit, then a fifth decoder calls `with_native_receiving_adaptive_work` with a 64 item / 6 MiB copy quote.

- Asserts after every adoption that the Source holds 0 items for the credit.
- Asserts the quoted call is admitted, or refused with a typed error, never `Ok(false)` for 64 turns.
- Before the fix: failed with "neither ran nor was refused: it waits forever" (held items reached 1,834,922 of 2,097,152). After: passes (held 0).

## Results

Native, `-j 4`, `C:\t\fjob`:

- `semio-framework-job-context` (testkit, all targets): all pass, including `original-native-progress` 18/18 (new test included), `original-native-receiving-context` 6/6, effect-provider 6/6 (one flaky failure on one run, passes alone), except `original-return-and-retirement-contracts`: 23/24, the failure `law_3::quoted_original_close_denies_zero_fuel_and_preserves_partial_owner` is pre-existing (fails identically without my change).
- `semio-framework-job-context-step` lib 6/6.
- `semio-framework-action-bus` lib 35/36; the failure `settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change` is pre-existing (fails identically with `narrow_credit` removed).
- `semio-framework-job --test original-work-grant` does not compile (type errors in `🧪️testing/📬️payload`, peer work in progress, not touched).
- Not run: `semio-os-store-replay-post` and the plugin typed-operations crate are outside the 🧰️framework workspace (`cannot specify features for packages outside of workspace`); they call `adopt_original_credit` only through the unchanged signature.

## Left open

- (c) A need the Source can never cover is still a silent wait. `with_native_receiving_adaptive_work` cannot tell a wait on returnable stock from a need above the Source total; that needs the Source's total issued stock exposed from the budget. Not done.
- A live birth scope still claims up to half the turn grant (1<<20 items) until its first adoption or close; with one slot per Budget this is bounded to one scope per Source.
- Rebuild the FEM browser build and probe the Command panel to confirm the effect in the real runtime (not done here).
