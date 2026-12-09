# Job-context close denials (2026-12-08)

## Verdict
The clamp in `OriginalReturnScopePlan::quote_mode` did NOT cause the failure. The test encoded behaviour that ended on 2026-11-28 (commit 5176def11ec, cold routing).

- `quoted_original_close_denies_zero_fuel_and_preserves_partial_owner` closes `ControlledRetirement::retain(7u64)` through `close_original_effect_step`. It never enters a receiving scope, so `quote_mode` is unreachable from it. `quote_mode` is referenced only by the receiving state, owned receiving, and the return budget and scope files.
- A `u64` is a plain inline owner, so `retirement_cold_bytes` is `Some(0)`. `ControlledCore::step_original` then drops it in one unit (`original_is_untouched` plus `cold_drop`). The loop runs exactly one denial and one step, so `denials > 1` cannot hold.
- The cold routing law is `cold_plain_source_closes_in_one_unit_with_the_same_net_release_as_the_ladder`, fixture `❄️cold-routing.json` in the value source custody tests. The test file was last committed on 2026-11-10, before cold routing existed.
- Baseline before my edit: `test result: FAILED. 23 passed; 1 failed` (`assertion failed: denials > 1` at `🎟️work/🦀️.rs:19`).
- I did not run the test with the clamp disabled. The call graph and cold law prove independence, and the build host was at 11-16 GiB free disk with both guard slots held by other jobs. The clamp file was never touched or toggled by me in this task. No restore was needed.

## Fix (test only, no clamp change)
`🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/`
- `🦀️.rs`: shared helper `denied_before_every_close_step` (zero-work loan denial before each real step, owner, quote and heap untouched, returns the step count). The two tests below use it and the fixture numbers.
  - `quoted_original_close_denies_zero_fuel_once_and_drops_a_cold_plain_owner_whole`: new, `u64`, exactly `coldPlainOwnerCloseSteps` (1).
  - `quoted_original_close_denies_zero_fuel_and_preserves_partial_owner`: kept by name, now closes a non-cold fault message owner and requires at least `partialOwnerMinimumCloseSteps` (2) steps.
- `🔣️.json`: added `coldPlainOwnerCloseSteps: 1` and `partialOwnerMinimumCloseSteps: 2`.
- The clamp and the `🧪️tests/🎟️scope-quote/` fixture are unchanged.

## Results (exact)
`semio-framework-job-context --features testkit`, all tests, 0 failures. Every line was `ok`:
`0 passed`, `6 passed`, `3 passed`, `4 passed`, `17 passed`, `6 passed`, `1 passed`, `1 passed`, `6 passed`, `25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s` (original-return-and-retirement-contracts, was 24 with 1 failed), `2 passed`, `9 passed`, `1 passed`, `1 passed`, `1 passed`, `0 passed` (doc-tests).

`semio-framework-job-return-budget`:
- `test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (scope-quote)
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

`semio-plugin-instance-typed-ops` (via `root-cargo.sh`):
- `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## Framework files changed (mtime)
- `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/🦀️.rs`: 2026-12-08 11:55:27
- `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/🔣️.json`: 2026-12-08 11:55:21

Not changed in this task: `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs` (mtime 2026-12-08 11:27:53, from the earlier work).
