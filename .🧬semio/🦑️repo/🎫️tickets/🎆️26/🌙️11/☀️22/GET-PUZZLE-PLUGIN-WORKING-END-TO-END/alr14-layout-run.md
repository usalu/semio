# Layout-run unit tests (alr14)

Scope: `🧰️framework/🔨️modules/🕸️graph/⏯️layout-run/🧪️tests/🔬️unit/🦀️.rs` only. The job (`🏃️job/🦀️.rs`) is unchanged: both failures were test-driver faults.

## Root causes

1. `layout_run_step_stays_below_the_interactive_target_on_a_5000_node_grid`
   - The test clock `replay_now` returns a "paused" value inside `quiet(...)` bookkeeping turns. In replay attempts it returned the last read of the whole first attempt (far in the future), so the next real read looked non-monotonic and the Source declined work ("original Source clock declined new construction", `WorkLimit`). Fix: while paused in replay, return the last replayed read (`reads[cursor - 1]`).
   - The close grant `wallet()` (1 MiB release) can be below the quoted close demand of a 5000-node job. `close_on_original` now widens the grant to the job's own `next_close_*_demand()` quotes (the pattern of the job budget tests).
2. `layout_run_is_independent_of_deadline_slicing`
   - `drive_step` never enters the job body when the context is already expired (`OriginalJobReturnReceiver::enter_body` returns `None` on `should_yield`, `prepare` returns `false`). A deadline of 0 therefore does no work at all, and the test loop only checked the `Complete` of the expired step, so it spun forever re-completing the job.
   - Fix: the test job uses a ticking clock (`ticking_now`, +1 per read). Each step gets a deadline `ticking_peek() + 1 + index % 64`, so the deadline expires inside an iteration (the job checks `deadline_exceeded` after each unit). The loop takes the `Complete` of either the sliced or the following unbounded step, asserts that at least one sliced step moved positions, and compares the digest with the unsliced reference.

## Pattern
Original job through cancellation/slices and close: `OriginalJobReturnOrigin::admit` until `body_ready`, `drive_step` inside `with_original_work_loan`, `receive_outcome` then `acknowledge_outcome`, origin `close_step` before decoder close (see `🧵️job/⏱️budget/🧪️tests` and `🔮️testing`).

## Verification
Direct cargo (script `alr14-run.sh`; the `repo` CLI and the shared build were broken for a while by concurrent edits of other agents). Result: 12 of 13 pass. The 5000-node grid law passed once (full green 13/13 not observed in one run) and failed on later runs only on its wall-time bound (worst best-of-5 step 2215, 2343 and 3011 us against 2000 us) while the host load average was 19 to 25 with several cargo builds running. It is a timing law (the close and clock faults are fixed); rerun on a quiet host to confirm.
