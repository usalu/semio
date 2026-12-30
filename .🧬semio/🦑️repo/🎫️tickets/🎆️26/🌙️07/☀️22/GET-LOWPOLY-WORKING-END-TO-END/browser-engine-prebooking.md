# Browser engine prebooking audit

repo scheduler run --peak-mb=4300 --lane=wasm -- repo ... uses the scheduler estimate to size its scheduler reservation and job limiter. For a nested executable named repo it also acquires a genuine host grant through createTestFileCapacityV1 and passes the grant environment plus SEMIO_SCHEDULED_JOB to the child. However, the host grant helper sizes its own test-file request and nested command floor; the scheduler's peak is not passed to it. Therefore --peak-mb alone does not establish a 4,300 MB physical host booking even though the child receives an authenticated grant. An already inherited grant is reused rather than replaced.

The documented explicit prebooking route is, for example:

`SEMIO_BUILD_TOOL=semio SEMIO_BUILD_MODE=release repo capacity run --memory=4300 -- repo './📜️script.ts' dev browser-tools graph`

Use surface in place of graph for Surface, and schedule one only when the coordinator determines it will not duplicate live work. In a context without an existing inherited grant, capacity run creates a retained request with zero fixed block and 4,300 MB per-job memory, waits for real host admission, checks the live reservation and CPU before spawn, and carries the issued grant and plan to its child. The nonexclusive nested host gate inherits a live matching grant rather than booking a second complete grant; the compiler planner reads its live job memory. A smaller inherited parent is not enlarged by wrapping it: the exact-grant check refuses when the carried reservation is below the request. Do not remove or forge grant environment to evade that check.

This route does not guarantee completion or eliminate every possible additional unit growth, exclusive request, fleet decision, or disk/pressure refusal. Verify the granted size, compile unit budget and any subsequent capacity diagnostics in the actual run; the earlier failures were admission tempfails, not compiler diagnostics. The audit started no scheduler, compiler, browser or build and changed no capacity policy.

## 05:07 UTC retry with final-unit offload

The explicit capacity command stayed in its 512 MB launcher queue and never opened a 4,300 MB booking or started an engine child. I stopped that request. The browser-tools owner now has one smaller-starting sequential Surface and NodeGraph request with `SEMIO_OFFLOAD=finals`. The current Rust unit publisher accepts primary linked final units in this mode, including the browser WebAssembly component type under the existing target policy. The final compiler units can therefore attempt eligible worker placement while the ordinary owner keeps the publication authority and the local fallback. This is separate from the earlier whole-action fleet request, which never started a worker. Actual offload or publication is still unverified.
