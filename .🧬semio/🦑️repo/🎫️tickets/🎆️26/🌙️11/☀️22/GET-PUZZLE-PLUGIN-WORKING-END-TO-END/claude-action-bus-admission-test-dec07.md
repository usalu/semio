# Action-bus settled-construction admission test failure (2026-12-07)

Test: `admission::tests::settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change`
(🎯️action-bus/🚪️admission/🧪️tests/🦀️.rs:127). Fails at line 140 on `assert!(!settled.unwrap())` for the first starved grant (`below(quote)`, one item fewer).

## Verdict: not caused by our ticket's changes

- The test is byte-identical to HEAD. It never reaches `narrow_credit`, `narrow_scope`, `narrow_original_credit/scope`, `ErasedToolJob::close_step` or `hold_text`: it only drives the fixture caller, `admit_original_construction_settled` and teardown.
- Whole `--lib` suite: 35 passed, 1 failed (only this test).

## Measurements

- `original_construction_settled_turn_quote` = 30 items, 18286 copy bytes (refresh chain charge 9 items / 6448 copy + settled business 21 items / 11838 copy, slack 3236).
- Minimum grant that settles: 21 items (sweep 15..30: 21..30 settle, 20 and below refuse). So the 9-item refresh part of the quote is never spent in this turn.
- Probe inside the turn: business sees the full 30 items of the grant, so no origin refresh is charged to it.

## Root cause (likely)

`OriginalJobFixtureCaller::admit` (⏱️context/🧪️testing/🎟️caller/🦀️.rs:21) now builds the Source admission with `.with_logical_clock(clock)` (uncommitted peer work in ⏱️context/🎟️source/*, a Source with a logical clock). With the logical clock the hidden origin is no longer due a refresh on later turns, so the turn quote, which by design adds the per-turn origin refresh (`original_return_refresh_turn_quote().beneath(..)`), is an upper bound that is 9 items loose in this fixture. The test pins exactness, which only holds when the refresh is due each turn. The quote code (🏭️construction, 🌱️birth) is unchanged since Dec 4/5.

## Not fixed

Removing the looseness cleanly needs the owner of the logical-clock change to decide: either the fixture/test must make the origin stale per turn (for example a ticking clock), or the test should assert exactness against the refresh-free minimum when the origin is current. Each build iteration here costs about 5 minutes under the shared host, and the choice changes peer-owned semantics, so no code was changed.

## Files changed

None (temporary debug edits to the test file were reverted to the original).

## Fix (superseded by "Fix (Dec 8, verified)" below)

Root cause (code reading, not the logical-clock theory): the quote is the contract and is right. `original_construction_settled_turn_quote` adds `original_return_refresh_turn_quote()` because the origin refresh is paid by the turn's caller from the turn's grant, via `StepContext::admit_original_return_origin()` (as `OriginalJobFixtureCaller::admit_decoder_step` does). Whether it is due depends on the Source turn identity (`refresh_turn`: no charge only when `origin.source_turn() == input.source_turn()`), not on the clock, so `.with_logical_clock(clock)` is not involved. `OriginalJobFixtureCaller::turn_with_decoder` only services the birth chain while `return_birth_requested()`; after the prerequisites it never pays the refresh. The test's closure called `admit_original_construction_settled` directly and so never spent the 9 refresh items: the minimum settling grant was 21, the quote 30, and the "one below the quote" grant still settled. The test, not the quote, deviated from the caller contract it claims to pin.

Change: the test closure now pays the origin refresh first, exactly as a real caller does, then admits the construction: `|cx|{if !cx.admit_original_return_origin()?{return Ok(false)}admit_original_construction_settled(...)}`. No production code, quote, or fixture changed. The refresh being unaffordable returns `Ok(false)` (not settled, no state change), which is what the starved grants must observe.

File: `🧰️framework/🔨️modules/🎯️action-bus/🚪️admission/🧪️tests/🦀️.rs` (the `attempt` closure of `settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change`).

Test results: NOT VERIFIED. Seven attempts of `repo capacity run --memory=3000|2500 -- repo cargo ... test -p semio-framework-action-bus --lib` between 22:10 and 03:30 never reached the test binary: four ended with exit 2 inside the graph/authorizer phase with the log truncated (2 MB cap), one failed with a peer-induced tooling error (`Export named 'sizeHostNeedV1' not found in .../host-capacity/🟦️.ts`), one with `"refuseBuildV1" has already been declared` (peers editing the repo tooling), and the last two sat in the capacity queue for over 30 and 80 minutes (host load 25, swap crowded, only about 2.7 GB grantable). The job tests (`original-native-progress`, `original-core-budget`) were not run: the change touches only the action-bus test closure and cannot affect them. Re-run the one `--lib` command when the host is quiet; expected 36 passed, 0 failed.

## Fix (Dec 8, verified)

Root cause: the test funded its turn with `original_construction_settled_turn_quote` (business plus the 9-item origin refresh) through `OriginalJobFixtureCaller::turn_with_decoder`. That fixture turn pays the origin refresh and receiving service from its own widened headroom, outside the callback's grant, so the callback only ever saw the business part. The quote was an upper bound there, and "one below" still settled. Calling `admit_original_return_origin()` in the callback did not help because the refresh was not due inside the loan.

Decision (a, via the fixture's own exact-quote API): production code is unchanged. The test now computes the business grant from `original_construction_settled_quote`, asserts `OriginalJobFixtureCaller::refreshed(business)` equals `original_construction_settled_turn_quote` (so the turn quote is pinned as refresh plus business), and drives `refreshed_turn_with_decoder`, which funds the turn with that refresh quote and shows the callback only the business grant. Exactly the business grant settles. Items-1 and copy_bytes-1 refuse with no state change and no heap effects.

Files changed: `🧰️framework/🔨️modules/🎯️action-bus/🚪️admission/🧪️tests/🦀️.rs`.

Result: `test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s`
