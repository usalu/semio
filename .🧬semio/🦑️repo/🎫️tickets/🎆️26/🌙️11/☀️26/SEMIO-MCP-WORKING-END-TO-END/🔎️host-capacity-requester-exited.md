# Host capacity refused: "The process that requested host capacity has exited"

## Root cause
- The native door (`repo-cli/script-runtime/parking/door/🦀️.rs`, `requester()`) sets `SEMIO_HOST_CAPACITY_REQUESTER=<pid>:<startMs>` to its own identity in the environment of every runtime it spawns.
- The resident service (pid 55500, started 22:12) was spawned by such a command and inherited `SEMIO_HOST_CAPACITY_REQUESTER=38740:1796849744848`. Process 38740 is gone; the service lives on.
- `reserveGraphPlanCapacityV1` copied `process.env`, removing only GRANT/PLAN/HANDOVER, so the stale requester stayed. `withHostCapacityV1` (gate `🟦️.ts` line ~459) reads it with `requesterOfV1` and refuses with `abandoned` as soon as `alive(pid,startMs)` is false, before queueing and again while queued.
- Therefore every graph plan asked by the long-lived service is refused for as long as the spawning command is dead: deterministic for that service instance, intermittent across builds (depends on whether the spawner is still alive, which explains the earlier gateway and note builds).
- Ruled out: pid reuse (start time is compared), sandboxing, the watchdog `kill-hung-tools-exec.sh` (only kills `repo tools exec --light`; 38740 was not one), IPC disconnects (the check reads only the environment variable), stale lease.

## Fix
- `gate/📖️status/🟦️.ts`: new `ownedRequesterEnvironmentV1(environment)` binds the requester to the calling process (`ownProcessIdentityV1`), alive for the whole wait.
- `library/build/host-capacity/🟦️.ts`: `reserveGraphPlanCapacityV1` builds its environment with it. Client lifetime stays covered by `input.signal`; a refusal now only happens when the requesting process itself is gone.

## Tests
- Fixture `library/build/host-capacity/🧪️tests/🧮️graph-plan/🧫️fixtures/🔣️inherited-requester.json` (absent, malformed, dead, other-live inherited requester; expected owner is the own process).
- Test "a plan request is owned by the process that makes it ..." in `🧪️tests/🧮️graph-plan/🟦️.ts`: owner pid equals own pid, start time cross-checked with the clock, alive, and a plan is reserved and released in each case. Passes with bun directly (`bun test ./🟦️.ts`).
- Oracle: independent clock-based start time check only; no third-party library for this.
- In the same file 4 other tests fail (fair queue ordering, partial fitting retry, 16 GB, forecast ramp). "fair queue ordering" fails identically with my change reverted, so those are pre-existing (they were run while the other cargo build competed for memory).

## Restart
The running service still has the old code and the stale variable. Once `🗑️generated/note-r-last.txt` exists (build retries exhausted), stop resident pid 55500 (`kill 55500`); the next `repo` command starts a fresh service from the new source. Not restarted now because the note build is running.

## Verification

Run on 2026-12-10 with `repo test-file -- .../🌡️host-capacity/🧪️tests/🧮️graph-plan/🟦️.ts` and with bun directly (`repo tools exec --light bun -- test ./🟦️.ts`).

- Before the test repairs: 13 pass, 4 fail (deterministic, also in isolation with `-t`, so not load flakes).
- Revert experiment (in memory only, no tree edit): `revert-owned-requester-preload.ts` mocks `ownedRequesterEnvironmentV1` to a plain copy (the old behaviour) via `bun test --preload`.
  - The new inherited-requester test fails (`absent` row: owner pid undefined instead of the own pid).
  - End to end (`dead-requester.test.ts`): with the revert a plan request carrying a dead inherited requester is refused with "The process that requested host capacity has exited"; with the fix it is granted. The four old failures are identical with and without the revert, so none of them is caused by the fix.
- Classification of the four other failures (all pre-existing, none flaky, none caused by the fix):
  1. fair queue ordering, 2. 16 GB case, 3. partial fitting retry: the shipped `🔣️policy.json` was retuned by a peer (`memory.floorBasisPoints` 1250 -> 2000, `headOfLineMilliseconds` 60000 -> 1800000, new `lightLane`, `unobserved`, `pressureCharge`). The tests hard-code the 12.5 % floor (2048 MB on 16 GB; the probe showed floor 3276 MB), so the plans queued forever. Every other gate suite already uses the pinned classic policy `pinnedBuildPolicyV1` (`host-capacity/🧪️tests/📌️policy/🟦️.ts`); this file did not.
  4. forecast ramp: the gate now lets a waiting request draw from the grant of an ancestor process (`🪆️nested-lease`, "runs inside the grant of graph-plan ... the machine budget is not charged again"). The test spawned its "independent" contender as a child of the grant holder (the test process), so it was legitimately granted inside the plan's grant.
- Fixes (test only, `🧪️tests/🧮️graph-plan/🟦️.ts`): the policy is imported as `pinnedBuildPolicyV1`; the contender is started by a short-lived launcher that spawns it detached and exits, so it is orphaned and not a descendant of the holder (its pid is written to `contender-pid.json` and checked against the body it writes).
- Result after the repairs: 17 pass, 0 fail (bun directly and via `repo test-file`).
- Not done: the running resident service (pid 55500) was not restarted.
