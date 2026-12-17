# jobclose report

## Finding
Neither candidate is the cause. The failing test calls `ControlledRetirement::selected_demand` directly and never goes through `factory_ticket_demands` (a). Candidate (b) touches clone cursors, not retirement.

An untouched `vec![7u8;1799]` is a cold owner. `ControlledRetirement::next_demand` in `🎮️controlled/🦀️.rs` returns `{release_bytes:1799, depth:1, copy_bytes:0}` for it, because `retirement_cold_bytes` is Some(capacity) and at most `COLD_RELEASE_CEILING_BYTES` (65536). The close is a single physical release of the backing with no payload copy, so it is not under-quoted. The old assertion `copy_bytes > 64` assumed a paged byte copy, which the cold quote deliberately skips. The test was stale against the cold-quote law, not a regression.

## Change
`🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🦀️.rs`, test `effect_close_yields_on_a_narrowed_turn_that_cannot_fit_then_completes_on_a_wider_one`:
- The narrow grant now also narrows `maximum_release_bytes` to 64, so the exact demand (release 1799) cannot fit.
- It asserts that the demand exceeds the grant in a currency (copy or release).
- It asserts that the demand is identical when re-quoted.
- It asserts that the narrow turn yields without calling the cursor.
- The wider turns' progress must `fits` the lent grant.
- The total released across wider turns must equal exactly the quoted `release_bytes` (new, stricter: exact receipt).

No engine or other file was edited.

## Verification
`semio-framework-job --features testkit --test original-close-context`: 9 passed, 0 failed, including the restated law (log `🗑️generated/jobclose/job2.log`). The first attempt without `--features testkit` failed to build.
value-retirement (37) and the store `retained_clone_tests` (13) were not re-run: the only edit is a test in the job crate, so neither can be affected. Delete `🗑️generated/jobclose/` when done.
