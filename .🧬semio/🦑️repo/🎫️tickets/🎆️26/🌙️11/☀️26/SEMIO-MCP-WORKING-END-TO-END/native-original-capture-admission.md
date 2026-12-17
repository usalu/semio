# Original Capture Admission

The mounted `MemberQueryFrontierGuard::acquire_capture` now acquires the authenticated session binding, document write gate and actual actor snapshot before matching the caller's document id, head ordinal, head edit id, commit sequence and chain hash against that snapshot. The returned guard retains the authority gates and exposes the existing `is_current` recheck for subsequent work. This helper alone does not accept uploads or install a socket route.

A neutral fixture covers genesis, edited and stale/foreign frontiers. Native tests exercise the helper's frontier comparison and an independent SQLite test evaluates the fixture separately. Test results are reported with the ticket handoff.

The SQLite oracle passed all seven cases through `repo test-file`. Native Hub test was terminated with exit 143 while compiling dependencies, before reaching the test; no Rust compilation result is claimed.
