# Rust landing gate waits 29 minutes per group (g1-server-1348)

## Finding

The groups were not waiting for a worker. The client reports `infrastructure: deadline 1740000 ms` only after the scheduler reported the action as executing
(`offload/client/🟦️.ts`: a queued action ends after 120 s as `queue-timeout`). A worker had taken each group and did not answer within the execution deadline.

| run | group | answer | seconds (from the ask) |
|---|---|---|---|
| 0359Z | 1, 2 | g1-m16 | 662, 892 |
| 0359Z | 3 | deadline, then here | - |
| 0456Z | 1 | g1-m11 | 1434 |
| 0456Z | 2 | g1-m20 | 1573 |
| 0456Z | 3 | deadline, then here | 1861 |
| 1034Z | 1 | deadline, then here | 1782 in total, so about 40 s here |

Two other groups of the 1034Z run came back as `remote-failed-local-redo` (case-sensitive partition unavailable, a missing manifest
`os/🌊️flow/🖥️host/✒️host-edits/📦️packages/🦀️rust/Cargo.toml` in the worker overlay). That is a separate fault, not fixed here.

A scheduler request that no worker can ever take already ends at once (`placementAnyCandidateV1`).

## Staged fix: `~/.local/share/semio/rust-wait-stage`

- `gate.hedge` of `🦀️rust-change/🔣️.json` (schema definition `Hedge`): `queuedSeconds` 60, `executingSeconds` 300. Both are separate from the compile budget (1500 s).
- A group the fleet declines runs here at once, as before. A group no worker has started after 60 s, or whose worker has not answered 300 s after starting, also runs here;
  the first answer counts and the other run is cancelled. A local run that was killed waits for the fleet.
- Groups already run in parallel, so the next groups are asked while one runs here.
- A shared native batch ends only once every group in it is cancelled.
- The gate prints that a worker started a group and why it runs here too (English and German).
- Kept in the rust-change policy and not in the land policy, whose file two other stages change.

Cost: a slow group now compiles twice, on the worker and here; the local run still waits for its capacity grant.

Not changed: the declared need (`offloadJobs` 1 x 1536 MB, or the learned peak). It did not cause the wait, since the groups were placed.

## Checks

38 tests, 0 failures (gate, fan-out, families, new `🧪️tests/🏇️hedge` with fixture and Python oracle), repo bun 1.4.2, in a scratch mirror.
Not run: `repo stage test`, `repo stage typecheck`, `repo land check`.

## Slip during testing

A shell glob in the mirror matched test files through the `node_modules` symlink, so two runs executed unrelated repository tests on the hub
(one for about 23 minutes at low CPU until killed, one for up to 550 s). Failures from those runs say nothing about the stage.
