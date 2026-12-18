# Scheduler parked ownership

The optional `activity` port on `runScheduledInvocationV1` is passed to `runScheduledV1`. Its `park()` and `resume(signal)` surround only queued and follower polling sleeps. Runner heartbeat and execution remain admitted. Followers reacquire before scheduler transactions, watching and task-log callbacks, result replay, or leader setup.

A cancellation while parked aborts the sleep and is deferred until resume. If resume rejects, the scheduler performs only the small mandatory ticket cancellation and release, then propagates the failure; it cannot start another poll or callback. The port's park must reject without releasing ownership if it fails, and resume must honor its abort signal so shutdown can settle without waiting for capacity indefinitely. The production gateway does not pass this port yet.

Neutral order vectors and the focused `park.test.ts` cover sleep ordering, the SQLite ordering oracle, follower cancellation held at resume, and rejected resume. No managed build or live daemon restart was started.

The direct `repo` focused runner passed 5 tests and 16 assertions in 311 ms, including both actual scheduler cancellation paths and follower wake ordering.

A further real queued-ticket cancellation case passed; final focused suite: 6 tests, 20 assertions, 487 ms.

The optional scheduler seam and its fixtures were subsequently removed: the rebooking audit shows the 500 ms polling resets the 60-second service taper, so the proposed integration cannot achieve the intended reduction. See scheduler-park-rebooking-audit.md.
