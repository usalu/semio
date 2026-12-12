# Resident graph service stuck on a stale capacity requester

## Root cause
- The native door (`repo`, `script-runtime/parking/door/lib.rs`) sets `SEMIO_HOST_CAPACITY_REQUESTER=pid:startMs` to its own identity in the environment of every runtime it starts. The resident service inherits the environment of the client that started it and keeps it as `process.env` for its whole life.
- `command/host` passes `{...ask, environment: process.env}` to `reserveGraphPlanCapacityV1` (slice-pool `reserve`, used at slice-pool :139 and :734). The gate (`withHostCapacityV1`, gate/index.ts :459 and :478) reads that requester and throws `abandoned` ("The process that requested host capacity has exited") as soon as the pid is dead.
- Once the starting client exited, every plan reservation was refused with `abandoned`. The pid was never the pool's workers: it is the original client, frozen in the resident's environment, so no worker replacement could help.
- The failure then matched no typed refusal in `failureRefusalCoreV1`, so it counted towards `sliceRestartSameCauseMaximum` (3) and became the never-retried `internal-repeated` refusal, which made the stuck state permanent.

## Fix
- `withoutHostRequesterV1` (gate/status): drops the requester variable. Re-exported from library `host-capacity`. Used for the graph-plan reservation of the resident (`command/host`) and of the sidecar head adoption (`withHeadCapacity`), both long-lived services. The resident's reservation is therefore never tied to an exited client.
- `requesterGoneOfV1` (resident `service/failure`): an `abandoned` `HostCapacityRefused` (also as a cause) is a handover (`host-graph-handover`, retry later, log `graph-requester-gone`) and is never counted as a repeated cause.

## Tests
- New `resident/tests/requester-gone` (2 tests): stale env refused as `abandoned`, same env without requester granted; 5 repeated abandoned refusals stay handover with streak 0, a real defect still becomes `internal-repeated`. Passed via `repo test-file`.
- Neighbour `tests/failure/same-cause` run again (see report).

## Not done
- No typecheck run, no full suites, the running resident was not restarted with the fix.
