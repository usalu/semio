# Received cut plugin roster — 2026-12-27

The WGPU issued scope imported a missing readReceivedCutScopedPluginRosterV1. The live-catalog owner now delegates its exact arguments to readReceivedCutPlaygroundSessionV1 and derives profile from the same Original invocation, matching the existing cut wrapper. No authority predicate was changed.

The independent JSON/AJV fixture exercises both profiles and asserts full argument forwarding and the projection result (run 20261227T044715656Z-35587-11vb6k, 1 test / 5 assertions). An unmocked import succeeds and rejects an unissued cut through the original guard (run 20261227T044722478Z-36218-bhkxbg). The previously missing named import was verified red before repair.

Read-only capacity status reported fresh Warden ticks 682 and then 683, no hold or flap, and code e323d18b54996e53. That is liveness evidence only, not proof of adoption of the newly promoted source. No service was restarted.
