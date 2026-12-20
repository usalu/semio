# Scheduler registrations and the no-cut fault, round 8

## 1. "multiple registrations" for g1-m10, g1-m11, g1-m14, g1-m15

Root: the drain never ended. `register` marks an older process of the same origin `draining` when it still runs a task and was heard within 30 s, otherwise drops it. Nothing ever retired a drained worker afterwards: `report`, `heartbeat` and `sweep` only dropped on lease expiry, and a drained process that keeps polling refreshes `lastSeen` (silence limit lease x 3 while waiting). So after the hand-over finished, both registrations stayed in `/status`, and the readiness view (`placementRegistrationsV1`, fed by `schedulerWorkers`) counted every row of the origin, draining included, giving `worker-registration-ambiguous`.

Idle restarts are not affected in the scheduler (`placementReplacedV1` drops an idle older process at once). A restart while a task was assigned (even one only just assigned, before its first heartbeat) took the drain path and then stayed ambiguous forever.

Fixes (invariant: one live registration per origin):
- `🗓️scheduler/🟦️.ts`: new `retireDrained`; a draining worker with no running task is dropped as `worker-replaced` when its last task is reported, when its heartbeat reconciles to nothing, and on every sweep. Its next poll answers `known:false`.
- `placementRegistrationsV1` (`🎯️placement/🟦️.ts`) skips draining rows; `schedulerWorkers` (`🩺️why-not-ready/🟦️.ts`) carries `draining` from `/status`. A draining process is not a live registration.

Live state: `repo fleet status` at 20:52 shows g1-m10, g1-m11, g1-m14 ready; the registration table itself needs the coordinator re-install to be changed (not run here, per the brief).

Residual: an older process that outlives its replacement and registers again (older `startedMs`) is still accepted as a second row (existing test expects it); it is not marked draining. Rust twins of placement and why-not-ready are unchanged (the shared corpora carry no `draining` field).

## 2. "no worker could take the operation: no cut"

Source: `🔌️client/🟦️.ts`, `runRemoteOperationV1`, after `replica.cut()`.

Correction to the brief: this check reads the **requester's own** replica cut (`readReplicaCutV1(root)`, file `.cache/f/<cut file>`), before any worker is chosen. g1-m07's cut is judged on g1-m07 and refused there as `behind` with `?`. So the fault means the machine that runs `repo fleet run` publishes no live cut (older daemon generation, or stale/missing cut file), not that g1-m07 does. The text therefore names both: the asked worker and the publishing machine.

Fix: typed fault `no-cut` (schema `faults` list, `fault.no-cut` en+de in `🧬️schema/🔣️.json`, variables `worker`, `origin`, `file`), same vocabulary as `behind` (`?` = no live cut at all). Texts state: an older generation from before the live cut, or a stale or missing cut file, plus the path.

## Tests (pinned bun 1.4.2, by path)

- `🗓️scheduler/🧪️tests/🟦️.ts`: 40 pass. The drain test now asserts retirement after the report (one registration, one `worker-replaced`, old poll `known:false`); new test: idle restart leaves one registration at once, busy restart holds two (one draining) across a sweep, then one after the report.
- `🩺️why-not-ready/🧪️tests/🟦️.ts`: 10 pass; new test: draining + live = registered, two live = ambiguous, only draining = missing.
- `🛰️remote-operation/🧪️tests/no-cut.test.ts`: 2 pass (typed code, worker, origin, en+de reason).
- Still green: `fleet-ranking`, `refusal-details`, `build`, scheduler `🔁️replaced`, `⚖️placement/🗣️standing`.
- Independent failure not touched: `🎯️placement/🧪️tests/🟦️.ts` worker-names text ("Known workers" vs "valid names").

No blockers hit; none reported. Coordinator re-install needed for live effect.
