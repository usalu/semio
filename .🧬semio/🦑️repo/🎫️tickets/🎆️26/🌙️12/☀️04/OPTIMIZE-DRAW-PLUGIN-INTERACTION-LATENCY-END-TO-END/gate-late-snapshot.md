# Late source snapshot: capture after capacity and scheduler admission

Base: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (called `B` below).

## Trace (before)

1. `B/🚪️door/📜️script.ts` -> `🏃️main/🟦️.ts` `runBuildDoorMainV1` calls `runBuildDoorV1`, which calls the snapshot hook `snapshotDoorV1` (`B/📸️snapshot/🚪️door/🟦️.ts`) before any route is served.
2. For a `root` command of the snapshot policy (`cargo`, `test-file`, `typecheck`, `test`) the hook waited for edit health, then `snapshotRunV1` (`B/📸️snapshot/🟦️.ts`) took the lane, advanced it incrementally (`⏩️advance`, journal delta) and printed "Capturing a consistent source snapshot for repo cargo ...". Only then did it spawn the same command line as a child whose checkout is the snapshot (`SEMIO_SOURCE_SNAPSHOT` set, so the child door skips the hook).
3. The child entered `runBuildCliV1` (`B/📜️script.ts`): phase `door.capacity` -> `withBuildCapacityV1` (`B/🌡️host-capacity/🟦️.ts`). For `cargo` that runs the scheduler single flight (`runScheduledInvocationV1`, `B/🧭️invocation/🗓️schedule/🟦️.ts`), then host admission, then the compile.

So the tree was frozen at step 2 and the 30 to 90 minute queue of step 3 came after it. The profile phase `source.capture` named in the liveness lines is the compiler-image capture of the child (`📥️source/🔏️closure/🏗️compiler`), unrelated to the user tree; the user-tree capture is the snapshot lane.

Dependencies on the early snapshot: none in capacity or admission. The estimate (`buildCapacityAskV1`) reads only the command line and learned estimates; admission uses the host store. The only tree-dependent input is the dedupe key: `cargoFingerprintV1` hashes the crate files below `repositoryRoot` (in the child: the snapshot root, so the key described the early, stale tree). The result binding (receipt, digest, used-file record, verdict `used/changed`) is produced inside `snapshotRunV1` around the child and is independent of when the capture happens, provided it happens inside the same call.

## Design

The door admits first, then captures, then spawns, all inside the admitted body.

- `snapshotDoorV1`: for a `root` command of the full route (`snapshotAdmitsFirstV1`: not a light operation of the door policy, aliases resolved, so `test-file`, `test`, `typecheck` keep their own admission) it runs `attempt` (edit-health wait, then `snapshotRunV1`) inside `withBuildCapacityV1(args, environment, body, {repositoryRoot: root})`. The body runs after the scheduler job started and the host grant is held.
- The grant and the scheduled job (`SEMIO_HOST_CAPACITY_GRANT`, `SEMIO_SCHEDULED_JOB`, offload pressure) are in the environment while the body runs, so the child, spawned from that environment, inherits them: its own `door.capacity` takes the inherited grant, its single flight runs directly inside the scheduled job. Nothing queues twice.
- Dedupe key: computed once by the parent from the live tree at queue time (`repositoryRoot` is the live root). Identical keys mean identical crate inputs at submission; the shared run compiles the tree of its admission, which is never older than any member's submission; an edit after submission that changes crate inputs gives a different key and a separate run. Different trees are never merged on a stale key as before (the old key came from the early snapshot, which could be an hour older than the compile).
- Cancellation: the admission wait uses the capacity control (SIGINT/SIGTERM), the body gets `AbortSignal.any([controller, granted.signal])`; a cancelled wait or health wait returns `130`. Preemption: `handle.preempted` is passed as the new `stop` port of `snapshotRunV1`, which ends the child with SIGTERM; `withBuildCapacityV1` then raises `capacity-preempted` and reruns the body, which captures again from the then-current tree.
- Result-to-snapshot binding: unchanged, receipt, used-file record, `verdict.valid|void` and ledger are written by `snapshotRunV1` for the capture of the admitted attempt. The "N of M files changed on the live tree while it ran" verdict now measures only the run, not the queue.
- Session: `attachAgentSessionV1` runs in the parent before admission so the queue orders the command by its agent, as the child door did.
- Edit-health wait moved inside the admitted body (as late as possible). Digest-mode commands (`run`, `run-many`) are unchanged: they keep a cut for their graph read and are planned by the service.

## Changes

- `B/📸️snapshot/🚪️door/🟦️.ts`: imports (door policy, options, profile); `SnapshotAdmitV1` and `snapshotAdmitsFirstV1` (l.21-30); `snapshotAdmissionArgumentsV1` (l.49); `snapshotRealAdmitV1` (l.55); `snapshotDoorV1` restructured into `attempt` plus admission (l.73-90); new port `admit`.
- `B/📸️snapshot/🟦️.ts`: `stop?:AbortSignal` in `SnapshotPortsV1` (l.39); child ended on `stop` (l.789-790, listener removed l.795).
- `B/📸️snapshot/🧪️tests/🟦️.ts`: `admitted` passthrough (l.35) for the three existing door tests; new tests: capture after admission holds an edit made while queued, rerun after preemption recaptures, cancelled admission ends with 130, `snapshotAdmitsFirstV1`/arguments rules.

## Test results

- `repo test-file` and `repo typecheck` waited in the capacity gate (3 to 4 GB needed, machine memory bound: more than 11 minutes without admission, the very problem this change addresses), so they were stopped.
- Direct run with the pinned bun and `SEMIO_HOST_CAPACITY=off`: `bun test ./<B>/📸️snapshot/🧪️tests/🟦️.ts -t "door|admission|live edit health|unrelated broken lane"`: 8 pass, 0 fail (the 3 existing door tests with the `admit` passthrough plus the 4 new ones plus the shared-lane door test).
- `tsc --noEmit` (root tsconfig, files door and tests): no error in `📸️snapshot`; two unrelated errors elsewhere (`🕸️graph/🧭️discovery`, an existing test of another area).
- Not run: the whole test file under `repo test-file` and a real queued `repo cargo`; rerun both once the gate admits.
