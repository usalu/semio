# CAD Platform Browser Expiry Recovery

The active browser waiter rereads each canonical preflight log on every poll. An old unsubmitted readiness timeout does not match its terminal parser, so the newly resumed preflight can append a single `Fleet preflight exited 0` that this waiter consumes. Duplicate or nonzero actual preflight terminals refuse. The current browser logs have no signed submission, and the active owner was left running.

A single lightweight expiry watcher, PID 38859 (wrapper 38849, tool session 7223), waits for exact prior owner 95106 and wrapper 95074 to retire. It only resumes when both canonical browser logs end with the actual unsubmitted expiry and neither contains a signed submission. It claims the resume exclusively, rechecks owners and logs, and invokes the existing `--resume-unsubmitted` path once. Live or inaccessible owners remain pending; missing, ambiguous or submitted evidence refuses. It does not submit a remote operation itself. The resumed browser waiter still enforces native platform readiness and a successful preflight.

Five schema-first vectors passed Ajv and a SQLite expectation oracle; the focused expiry and existing platform gate suites each passed two tests. The appended-preflight law also confirms duplicate successful terminal lines refuse. No browser, preflight or remote task was launched by this watcher at arming.

At 13:35:37 UTC, actual process and log evidence established the handover. Original waiter 95106 and wrapper 95074 were gone, both platform logs had an explicit unsubmitted expiry, and watcher 38859 started one replacement under wrapper 75730, Python PID 75746. Both platform logs gained a fresh waiting line. There is still no signed browser submission.
