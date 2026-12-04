# Issuer V10 Settlement Observation

At 2026-12-03 23:10–23:12 CET PID 5319 remained alive with its original start identity and no observed direct child. The scoped scheduler journal identifies this PID as the runner of 6d02c05e-2800-440f-ac9c-e7ac1ffa1ee5 and continues to append heartbeats (through at least sequence 151) without completion. Its measurement remains in the PID-specific pending file. The physical capacity grant kYViKkOtXlcvsmowRuEPyw is absent from capacity status; the receipt lane has no visible .lock directory. These absences do not establish which actor removed the records.

The scheduler heartbeat runs concurrently with its work promise and stops before completion is transacted. A one-second read-only macOS process sample found the main thread mostly in kevent and briefly executing JavaScript, consistent with a responsive event loop rather than a synchronous cleanup stall. The source invokes the child exit promise, then synchronous lane release, then host grant cleanup, then scheduler completion; the observed events do not identify which awaited promise remains unresolved or prove a child exit status. Missing a child or seeing a staged result is insufficient to infer success.

No controls, cancellation, pending output, or dispatch were changed. No bounded recovery was implemented because the actual unresolved promise and cause are not demonstrated; a guessed timeout would risk treating unverified child success as valid. Future runs need phase-specific instrumentation and an owned child exit protocol, with failing rather than promoting unverified outcomes.

## Future Measurement Settlement

The ticket holder now starts its measurement and native demo through the Node owned child interface and the repository owned settlement primitive. It retains inherited output and abort handling. A lost terminal is rejected with the typed terminal-lost cause, and only an observed exit code of zero with no signal allows the scheduled work to succeed and publish the staged measurement. This change applies to future processes, not the already-running V10 holder.

The adjacent acceptance-capacity suite passed all eight tests with 52 assertions using `repo tools exec --light bun -- test` on `acceptance-capacity.test.ts`. JSON cases cover zero, nonzero, signal, and vanished child; a SQLite CASE independently classifies the results. Actual child success and cancellation were also exercised. The standard `repo test-file` route waited on unrelated edit-health failures and was stopped.

## Cancellation Before Completion

The observed V10 scheduler journal recorded cancellation at 1796336216638 followed by an ok completion at 1796336217051 and publication. Future measurement publication now checks the exact owned ticket and uncancelled successful finished record under the scheduler store transaction before renaming. A deterministic real scheduler test reproduces cancelled-then-ok completion and refuses publication; a successful uncancelled ticket publishes, and shared and mismatched outcomes are refused. The adjacent suite passed nine tests and 63 assertions. This change does not alter the already-running owners.

A follow-up preserves scheduler resubmission: publication accepts the original ticket or a canonical bounded `~n` successor, then checks the exact returned job and original request key against persisted successful uncancelled completion. An actual persisted successor fixture publishes; wrong keys, shared outcomes and out-of-range successors fail. The adjacent suite passed, followed by the expanded targeted publication test.

## V11 Managed Settlement

V11 staged its measurement while its holder remained live and its scoped scheduler kept heartbeating; its visible child and capacity grant were absent. This does not identify the waiting promise or prove a terminal result. A new integrated test used an actual file scheduler, actual owned child writing staged output, actual snapshot lane lease, and a capacity gate with a fake host sample. It observed child settlement, lane release, grant return, scheduler completion and guarded publication in order. The adjacent suite passed 10 tests and 79 assertions. The test did not reproduce V11.

For future measurement or demo holders, stderr now records timestamps at child spawn and successful settlement, snapshot release start and completion, capacity body completion and return, and scheduler work and return. The child markers include the child PID. V11 was not touched.

The managed test was extended to use the exact nested `repo tools exec --light bun` wrapper as its owned direct child. It passes the scoped scheduler and capacity directories, scheduled job and physical grant to the child, which verifies the inherited job and grant before writing a small staged result. It records spawned and settled child stages, releases the lane and grant, completes the scheduler and publishes under the guard. The targeted test passed in 975 ms with an eight-second abort and a fifteen-second test timeout. No live owner was touched.
