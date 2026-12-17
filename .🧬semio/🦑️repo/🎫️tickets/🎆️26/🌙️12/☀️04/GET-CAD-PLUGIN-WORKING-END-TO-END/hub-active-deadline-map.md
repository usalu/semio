# Active retained CAD deadline map

Read-only inspection of current physical stage and runner PID 49377 on 2026-12-13 23:14 UTC, elapsed about 47 minutes. Actual process had no SEMIO_BUILD_BUDGET_MS, script-stall/tree/defunct or progress-idle override. All bounds below remain subject to a tighter actually issued ancestor and cancellation.

The exact online private-snapshot build-orchestration selection receives a phase control of 2×86400000 + 5400000 + 900000 = 179100000 ms (49 h 45 min), issued in 🌎️hub/📦️packages/🟦️typescript/📜️script.ts:48. The owned route requests zero extra test budget under it, so generic exact-CAD 8 h test and 8 h 15 min phase are not the separate operative limits for this route.

Native release Cargo renews its idle window of 3600000 ms from actual activity and has a nonrenewable maximum min(86400000, 21600000 + 600000×planned units), created after unit planning in native-build/🟦️.ts:467. Production compiler ancestor has a 24 h ceiling. A plan with 108 or more units reaches the 24 h cap.

Trusted catalog materialization issues a new fixed control at entry in materialized-bundle/🟦️.ts:109–110. With the actual build-budget override absent, its limit is 86400000 ms (24 h), reduced if an enclosing control is tighter. That control covers retained component build, actor derivation and catalog materialization; actor codegen uses budgetMs zero with the inherited phase, not a new independent 24 h. Its checkpoint callback checks the control only and does not itself publish progress. Native compiler logs/real child output and process CPU can surface progress; do not infer a live heartbeat from a stale lease label.

After publication, withHubCadClientControlV1 issues 5400000 ms (90 min) for client work. Hub readiness uses a 300000 ms no-observable-progress bound; each timed HTTP fetch defaults to 30000 ms; artifact creation has a 300000 ms wall deadline; socket connect polls 200×50 ms, Welcome and other frame waits default to 15000 ms, and close waits are 15000 ms. All run under the client control.

Independent script watchdog defaults: 600000 ms without observed progress plus 1800000 ms descendant CPU idle (or 300000 ms if a defunct child), checked every 30000 ms, with 14400000 ms maximum declared-wait episode. It can stop a genuinely stalled process earlier than the absolute limits. At the observed <1 h elapsed, neither 24 h nor 49 h 45 min limit is near; this is not a guarantee against smaller ancestor, watchdog or capacity failure.
