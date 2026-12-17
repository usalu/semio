# Job Pre-existing Failures Fix (2026-12-14)

Four `semio-framework-job` tests failed independently of the `declined_clock` birth change (kept untouched).

## Causes and fixes

### 1. `original-close-context::effect_close_yields_on_a_narrowed_turn_that_cannot_fit_then_completes_on_a_wider_one`
- Cause: the controlled-retirement cold-release law (`COLD_RELEASE_CEILING_BYTES` = 64 KiB, `next_demand` in `🌱️value/♻️retirement/🎮️controlled/🦀️.rs`) quotes an untouched owner within the ceiling as one release-only step (`copy_bytes: 0, release_bytes: 1799, depth: 1`), independent of the body. The test's 1799-byte `Vec<u8>` is cold, so `demand.copy_bytes > 64` was an obsolete premise.
- Decision: the test is stale, the implementation is the documented contract (covered by `original_controlled_cold_quote_is_body_independent_and_the_step_agrees_with_it`). The test's intent (a narrowed turn that cannot fit yields without running the cursor, a wider turn completes) is kept: the narrowed grant now limits `maximum_release_bytes` to 1024 and asserts `demand.release_bytes > small.maximum_release_bytes`.

### 2. `original-fixture-caller` (monotonic clock observation, narrowed loan restore, work loan preserve)
- Cause: commit 762 changed `ClockStride::read` so a regressed reading overwrote `last_read_us` with the stepped-back value. That made `latest_us` non-monotonic (999 after 1000, 1000 after 2000) and let a persistently regressed clock stop yielding. A new lib test, `a_regressed_clock_reading_yields_once_and_then_recovers`, expected the stride to rebase after a refusal, so a plain revert broke that test.
- Decision: implementation regressed; both contracts hold together. `ClockStride` keeps `last_read_us` monotonic and records the refused reading (`refused_us`); a stepped-back reading is refused, and the first later reading that advances past the refused one rebases on the stepped-back clock. A clock that stays behind without advancing keeps yielding and `latest_us` stays at the maximum. Subtraction is saturating on the rebase path.
- No test changed for this part.

## Results
`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --manifest-path "🧰️framework/Cargo.toml" -p semio-framework-job --features semio-framework-job/testkit --no-fail-fast`: exit 0, 25 target groups ok, 107 passed, 0 failed.

## Files changed
- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs` (fix)
- `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🦀️.rs` (obsolete expectation updated)
