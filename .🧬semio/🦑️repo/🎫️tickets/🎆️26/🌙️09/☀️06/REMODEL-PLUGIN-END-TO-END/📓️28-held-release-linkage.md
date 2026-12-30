# Held release linkage

Paint2d registers active stroke release promises at its owning shell root. The input ledger now retains those sources by root and includes them in the existing release barrier, so release-ordered commands wait for strokes as well as gesture lanes. Each registration has its own idempotent removal; different roots remain independent.

The focused ordering and teardown test initially failed on the missing export and passed after the repair. Actual Rollup linkage is being rerun by the release owner.

Paint2d cleanup unregisters and resolves all held promises before clearing them; cancel waits for `abandonStream` and resolves on either outcome. A focused neutral retirement-sequence test confirms an already-waiting barrier resumes, and a rejected source propagates its rejection without invoking the action. Both tests passed (seven assertions). This tests the barrier and reproduces the cleanup sequence; it is not a mounted React unmount test.
