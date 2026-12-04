# Scheduler Reload Candidate

The draft changes the existing root retry selector: a live Original playground no longer performs a fresh in-process retry after an authenticated concurrent edit. The original error escapes after the invocation and its custody retire, and the existing outer wrapper starts the same executable and arguments with bounded retries and capacity handoff. Source-cut playgrounds and component descriptions retain their existing in-process retry; received invocations continue to bypass the fresh-Original retry path. No scheduler admission or source lease code changes.

This addresses the observed sequence only when the original concurrent-edit error escapes the invocation; it does not automatically reload a fresh process that starts with an incompatible selected schema and no preceding authenticated edit. The existing schema mismatch stays a plain failure in that case.

The ticket-local test uses the real root entrypoint and wrapper, loads the modified selector from source in memory, compares language-neutral scope scenarios using SQLite, and tests exact restart arguments, drained invocation, generic failures, received invocations, cancellation and restart exhaustion. The managed test rerun and its result are recorded separately when completed.

The managed run before the source-cut fixture correction passed three tests (retired Original and exact restart, ordinary failure and received invocation, bounded exhaustion), and the scope test failed on the invalid `raster --source-cut` fixture. The corrected managed rerun remained queued for more than two minutes by host memory pressure and was cancelled. A short registered Bun query verified all five corrected request scopes. The added cancellation test has not yet run.

Cancellation analysis: with the former in-process retry, an aborted Original signal already refuses retry and lets its error escape to the same outer wrapper. That wrapper classifies typed concurrent edits independently of the signal; the proposed selector does not create a new outer restart path for such a failure. A normal `AbortError` remains a non-restartable failure.


## Applied verification

The simplified existing-selector change and its existing regression expectations are applied. The focused ticket test now imports the actual route selector. It passed five tests and 18 assertions against the live implementation, including exact replacement arguments, retired Original authority, held-source retry, received invocation behavior, cancellation, and exhaustion. The separate broad dev-birth test process was ended by the host warden before the selected test could run.
