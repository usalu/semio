# Fleet workload producers

## Health role (compile health)
- Crash cause: `healthWatchV1` (compile-health/round) reported a throwing round with `say job.failed {id,reason}` and no `names`, so the text loader refused with `missing-placeholder:job.failed:names` and the role exited 1. Fixed (`names:"-"`); test in `dead-round`. Real faults are now visible.
- Next fault revealed: `rust-graph-entries` (walk of root "" counted 539k entries > 500k; `.lake` 148k, `.venv` 26k). Added `.lake`, `.venv` to `excludedSegments` in `rust-change/🔣️.json`.
- Busy gate: `healthBusyV1` gated on the local scheduler queue, which never empties on g1-server. Now: warden hold still blocks; local queue blocks only when no other worker has an idle slot (`healthFleetIdleSlotsV1`, scheduler roster via `fleetWorkersV1`). Tests: `tests/host-pressure.{json,test.ts}` (+4 cases).
- Role restarted by terminating its child (sidecar supervisor respawned it). Jobs now start (log 19:13Z).
- Remaining blocker: jobs fail with "Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract; reinstall with `repo run repo-mcp:install`". Not run (it replaces the installed binary used by the running sweep).

## Broken sweep
- The command did settle once at startup, but the gate verdict ages out while the watch loop sleeps, so every later sweep hit "has not been probed yet". `brokenSweepOnceV1` now awaits `storeGateV1.settle(store)` (port `settle`) each sweep. Test added to broken tests. The running process must be restarted.
