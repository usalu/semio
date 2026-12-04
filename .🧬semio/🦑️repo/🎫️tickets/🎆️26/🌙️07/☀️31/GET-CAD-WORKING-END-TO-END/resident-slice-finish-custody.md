# Resident Slice Finish Custody

A slice worker’s finish callback set its settled flag before calling the optional learning sink and before invoking `worker.terminate()`. Either synchronous call could throw before the run was resolved or rejected and before the enclosing slot was released. An isolated real pool fixture reproduced the first failure: the completed owner remained unresolved and the queued peer never started. The real scheduler-learning adapter calls an async recorder and catches its rejection, so this generic contract defect is not evidence that it caused the observed live worker disappearance. The live graph later resumed independently.

The finish path now contains a synchronous learning-sink failure and invokes termination through a promise, retaining the existing bounded termination, reaping, limit-release and reservation-release chain. A schema-backed fixture with an independent SQLite oracle exercises a throwing learning sink, synchronous termination throw and a termination promise that never resolves. Both owners complete and both reserved grants are released in each isolated case. The focused real Bun law failed before the change and passed afterward: one test and 17 assertions.

An adjacent coalescing/cancellation run had 44 passes and two failures in older reservation cases; one timed out at its existing five-second limit and also timed out in isolation. Those tests use ambient host warden controls, but no unchanged-source baseline established the cause. Their failures are not counted as passes or attributed to this change. No live owner, scheduler, warden or lock was changed.


## Reservation fixture isolation

The earlier cancellation-wait failure was reproduced with an actual first progress event of `warden-held` (`guard`), while the test asserted that its injected fake reservation would produce the first event. The existing reservation-success case, previously timed out, passed both in the prior frozen source and current source when sampled later; the prior frozen cancellation case also passed at its sample. Those observations support host-dependent test timing and do not establish that the finish change caused either failure.

Only the two synthetic reservation fixtures now inject neutral warden, calm, pressure, claim and reaper ports. Their actual pool booking, reservation attach/release, wait progress and cancellation assertions remain intact; the fake PID no longer touches the host warden or reaper. Both focused cases passed independently, with three and five assertions respectively. No production capacity or cancellation policy changed.

The full follow-up across finish, cancellation, coalescing and grant-growth is running as a separate focused test command. At 13:50:48 UTC, its Bun PID 34237 was confirmed suspended in the live warden state (enforce, danger, hold). The log already showed the coalescing passes and five grant-growth passes. There is no combined terminal or additional failing case in that sample. The existing command remains owned and was not restarted.


## Grant-growth fixture isolation

A combined run reported two grant-growth timeouts while the Bun test process was independently observed stopped by the host warden for roughly 100 seconds. Both cases passed individually before editing when sampled under calmer conditions, so a deterministic product failure was not established. The synthetic grant-growth harness already used fake claims and fake PID 4242, but still called the real host calm waiter after restart and the real process reaper.

The harness now injects an immediate calm response and a no-op reaper. The actual pool grant, growth, restart, measured-scope, attach and release assertions remain unchanged, and no real policy or process was modified. The complete focused grant-growth suite passed 13 tests and 76 assertions, including both formerly timed-out cases.
