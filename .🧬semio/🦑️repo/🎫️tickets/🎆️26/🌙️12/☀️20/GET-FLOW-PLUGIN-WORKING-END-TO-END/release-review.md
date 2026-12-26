# Release review

The packed loader waits on `navigator.locks.request` without passing the load abort signal. If another tab holds the core lock, cancelling this page aborts its controller but leaves the lock request queued. The cancelled event cannot be emitted until the other owner releases the lock, so the notice can remain indefinitely. Pass the abort signal to the lock request and report cancellation on acquisition rejection. Test with one held lock and another scoped loader cancelling while queued.

This bounded source review did not execute browser or Rust tests.
