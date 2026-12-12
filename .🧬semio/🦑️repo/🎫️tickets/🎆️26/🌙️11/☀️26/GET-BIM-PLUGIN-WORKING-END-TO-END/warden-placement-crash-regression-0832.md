# Warden successor import failure regression

The restored production Warden passed its normal post-handover check in `20261210T083053227Z-34241-aftzew`. It matched the current source digest `4c71d575de95283b`, fresh validated memory and disk publishers, matching Warden and lock PID 78187, and OS process birth. Two consecutive samples advanced both tick and disk timestamp, and the log added no disk tick failure. This verifies recovery, not an atomic production cutover.

The existing handover draft still matches all eight production loop and main patch hunks and both schema hunks at exact offsets, checked in `20261210T083105315Z-39370-fl5cl6`. The unmodified ticket smoke test passed `20261210T083053226Z-34242-l6xfyr`, including a valid IPC candidate taking the scratch lock.

The additional real-process regression uses an actual Bun child importing the current Warden owner module. A test preload replaces only the machine-state schema binding in the loaded TypeScript bytes and removes Placement from the schema object, leaving the actual failing source expression intact. The launch uses private IPC. Existing live service files are never opened as writable, and both test owners use controlled observe-only ports and a test-owned scratch lock.

- Baseline `20261210T083246364Z-82172-8eh0ox` reproduced the exact Placement exception in the child. The current predecessor returned the source-change exit before establishing any successor readiness.
- Staged `20261210T083246353Z-82170-z7srs6` reproduced the same exception and child exit code. The exact staged predecessor took 115 further samples after the child exited. The same lock bytes were observed at every recorded sample and no handover fence, readiness frame or signal was issued. A neutral JSON fixture describes expected inputs and outcomes. An independent SQLite aggregate checked preserved ownership and sample count.

The first test preload intercepted a JSON loader and generated a Bun parser error. The final preload instead intercepts only the TypeScript owner and reproduced the actual Placement exception. The two retained terminal verdicts above use the corrected harness.

The fix remains staged. This proves pre-readiness crashed candidates do not stop the staged predecessor. It does not show production rollout, a real protected workload during handover, or candidate failure after readiness. A safe rollout still needs a sealed loadable closure, participating launchers on the common physical gate, candidate birth and generation checks, real first enforcement and disk acknowledgment, and a rollback path before the prior owner may relinquish authority. The restored production owner remains in place.
