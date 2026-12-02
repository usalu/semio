# Draw Retry Harness Safety

No harness was implemented. The requested retry boundary requires proof that the failed managed attempt and its grant have settled before a new attempt.

The capacity command implementation at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts` waits for the direct child exit inside `withHostCapacityV1`. Its graceful owned-tree termination runs when the wrapper is signalled or preempted; on an ordinary nonzero child exit, it does not establish that every descendant has exited. A failed workspace invocation could therefore leave an orphan that no longer has the wrapper in its live ancestry. Wrapper exit alone does not prove complete attempt teardown.

The same command normally enters `runSingleFlightCommandV1`, which can join a shared invocation. A journal entry matched by wrapper PID and attempt time proves ancestry for a recorded cancellation while that PID owns the running attempt; a joined invocation need not be beneath that PID. The absence of a match is safe to treat as failure, but does not establish that a failed attempt has no surviving work.

A safe implementation needs a first-party attempt lifecycle that owns or independently verifies all descendant identities and grant release before requeue, including early exits, joined invocations, and root cancellation. The current request explicitly requires stopping if termination cannot be proved, so no retry or disposable process test was introduced. No builds were started.

## Owned Command Alternatives

`runOwnedCommand` starts a detached process group and invokes owned-tree termination for cancellation, timeout, and delivery failures. Its normal nonzero path awaits `settleOwnedChildV1`, throws `OwnedCommandFailure`, and removes handlers; it does not explicitly terminate or verify the remaining group after the direct child has exited. `captureOwnedCommandResultV1` similarly stops the owned tree for capture failures or cancellation, but its normal terminal path joins the direct child without verifying all group members have exited. A detached child that does not retain the capture pipes is not excluded by that terminal evidence.

The capacity implementation bypasses single-flight only for the programmatic context with an explicitly supplied directory and no store. That route still uses the same direct-child exit and ordinary cleanup path; it does not add descendant settlement proof. No combined existing route found establishes both independent capacity ownership and complete process-group cleanup on ordinary nonzero exit.
