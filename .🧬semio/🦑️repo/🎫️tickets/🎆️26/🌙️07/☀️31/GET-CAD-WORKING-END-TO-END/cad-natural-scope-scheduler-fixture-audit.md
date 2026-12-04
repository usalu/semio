# CAD Natural Scope Scheduler Fixture

The g1-m06 natural-scope run (snapshot `374a98d1e419`) reported 13 failed Save cases and 30 passed cases. The failures converge on the missing `treeWindowSchedulerRef.current` in the test fixture, before export or readback assertions. The archive cancellation cases passed in that run. Production shell core creates the scheduler ref and initializes its scheduler before constructing the transfer scope; the test constructed a partial core through a type assertion and omitted it.

The fixture now provides the required scheduler and the existing current/edited segmented-save laws assert both deferral and release. This preserves the production checks and covers both delivery and edited-output refusal. A lightweight Bun TSX parse passed. An independent SQLite check of the existing language-neutral segmented cases confirmed that the same bytes are delivered only for the current revision. The coordinator owns the single official `repo test-file` rerun; this note does not claim that rerun has passed.

The `after-disk-preflight` producer was alive as PID 73315 when inspected, its driver had the matching exact owner header, and the follower was waiting for that owner and wrapper 73304. No browser or compile was started by this audit.
