# Receiving admission exit (2026-12-08)

Status: gate names added (in the pane build started 11:20:20); one defect proven from code and fixed in the stock scope plan (NOT in that build, rebuild needed). Not reproduced natively.

## 1. Named exits

`original_receiving_outcome_exact` (`🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`) now calls `note_silent_gate` before every `Ok(false)`; the first gate of a turn wins, so the wrapper's `receiving:adaptive-not-admitted` is only the fallback. Names: `receiving:decoder-admission`, `return-table-admission`, `cancelled`, `deadline`, `loan-deadline`, `quote-over-remaining-grant`, `no-plan`, `quantum-restricted-by-limit`, `quantum-over-fuel`, `escrow-reclaimed`, `plan-not-ready`, `turn-limit-empty`, `turn-work-zero`, `quantum-clipped-by-turn-limit`, `quantum-work-clipped-by-fuel`, `scope-body-no-outcome`. Cost: one thread-local set, as every existing gate. The cancelled/deadline split is logically identical to the old condition.

## 2. Native reproduction

Added law `worksheet_lifecycle_commands_pressed_on_the_navigator_settle_under_the_interactive_grant` (press route, 64-item `mounted_policy().preparation` grant, 50M fuel): it PASSES natively, so the harness does not reach the live state (held scope with 2 items is the difference; natively the scope is not left held at that point). Not reproduced at the shell level.

## 3. Defect proven from code

Live trace: quote = (64 items, 1 MiB copy) = the whole phase grant, `held_items 2 held_copy 211`, refused=None.
- `typed-operation-unit` sets `scope_items/scope_copy` to 0 when `cx.original_receiving_scope_held()`, so the quote is the whole phase grant.
- `OriginalReturnScopePlan::quote_mode` for a loaned scope needs `quantum + reserve*control` (control = 2+ items) from `fresh - setup(1 item) + held`, i.e. 66 > 65 items; `covers(wanted)` fails, `viable` fails (held 2 items is not above the control reserve), it answers `None`.
- `original_receiving_outcome_exact` returns `Ok(false)` (`receiving:no-plan`) with no refusal, every unit, forever (fuel and now_us constant, items and release plentiful).
- The same arithmetic applies to copy bytes.

Fix (general, one line, `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs`): a soft (not exact, not recovering) quote is clamped to what the grant funds after the setup row and the control rows (`fresh - setup + held - reserve*control`, items and copy bytes). Exact quotes are unchanged (still a typed refusal when over the grant).

Law (language-neutral fixture): `🧪️tests/🎟️scope-quote/{🦀️.rs,🔣️.json,🐍️.py}` test `a_soft_quote_of_the_whole_turn_grant_shrinks_to_what_a_held_scope_can_fund_instead_of_refusing`, with the live numbers; fails (plan `None`) before the fix, passes after. Oracle: sqlite arithmetic in the `.py` (63 fundable items).

If the live run still stalls after rebuild, the new gate name says which exit refused.

## Files changed
- after the 11:20:20 build start: `.../📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs` (fix), scope-quote tests (3 files), `✏️s/.../🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs` (new law, tests only).
- before it: `🧵️job/⏱️context/🛬️owned/🦀️.rs` (gate names).

## Results (exact)
- `semio-framework-job-return-budget`: `test result: ok. 14 passed` / `3 passed` / `9 passed (scope-quote)`; 0 failed.
- Base lib: `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.61s`
- Base `editor_laws`: `test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.55s`
- Strict lib: `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.46s`
- Transitional lib: `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.88s`
- `semio-plugin-instance-typed-ops --lib`: `test result: ok. 10 passed; 0 failed`
- `semio-plugin-reactor-turn --lib`: `test result: ok. 17 passed; 0 failed`
- `semio-plugin-reactor-turn-tests`: `test result: ok. 7 passed; 0 failed`
- `semio-framework-job-context --features testkit`, all tests: all ok (including `original-turn-reserve`, `original-park-state`) except `original-return-and-retirement-contracts`: `test result: FAILED. 23 passed; 1 failed` (`law_3::quoted_original_close_denies_zero_fuel_and_preserves_partial_owner`, `assertion failed: denials > 1` in `♻️retirement/🎟️context/🧪️tests/🎟️work/🦀️.rs:19`). It exercises retirement close of a `u64` owner with a zero-work loan, not the receiving quote; only my files were modified in `🧵️job` in the last 90 minutes. I did not revert to confirm it is pre-existing (shared tree), so this is unverified.
