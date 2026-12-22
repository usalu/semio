# 🪦️ Orphaned graph walk child (2026-12-22, pid 53099)

## Cause
The walk child imported `Worker` from `node:worker_threads` and passed it a `blob:` URL. Bun 1.4.2 throws `ERR_WORKER_PATH` for that, and `try{…}catch{}` swallowed it. **The walk child never had a watchdog.**

Second defect of the same kind: `heavy-questions/📜️script.ts` started the watchdog *module file* as a thread. That module only exports the source string, so the thread ran nothing.

Not affected: the project farm worker (global `Worker`). The owner pool child has its own watchdog file and was not changed or tested.

## Reproduction
- `orphan-watchdog/probe-ppid.mjs`: with `node:worker_threads` → `ERR_WORKER_PATH`. With the global `Worker` the thread starts even while the main loop is held, and `process.ppid` changes to 1 inside it after the parent is killed.
- `walk-farm/🧪️tests/🪦️busy-orphan` (existing law) failed before the fix: "the child outlived its read".
- `heavy-questions/🧪️tests/🪦️orphan` (new law) failed before the fix: "the child outlived its parent". A living grandparent holds the child's stdin open; otherwise Bun closes the pipe with the parent and the law passes for the wrong reason.

## Ruled out
- `ppid` cached in a worker thread.
- A thread not starting because the main loop is busy, or an unreferenced `Worker` being collected before start (global `Worker`).

## Fix
`startParentWatchdogV1()` in `🏊️project-farm/🐕️watchdog/🟨️.mjs` (global `Worker`, throws on refusal). Used by the walk child, the project farm worker and the heavy question child.

## Results (`repo tools exec --light bun -- test ./<file>`)
| Law | Result |
| --- | --- |
| walk-farm/tests/busy-orphan | 1 pass (failed before) |
| heavy-questions/tests/orphan | 1 pass (failed before) |
| project-farm/tests/worker-threads | 2 pass |
| walk-farm/captured/tests | 4 pass |
| project-farm/tests/captured | 8 pass |

`orphan-watchdog/probe-worker-boot.mjs`: the project farm worker still boots as far as its expected missing-init refusal.

## Open
- Why pid 53099 held 100 % CPU for 29 minutes is not explained. With the watchdog it would have ended with its parent, but a child whose parent lives is bounded only by the parent's request timeout.
- A parent that dies before the child reads `process.ppid` leaves `parentPid` 1, which the watchdog never ends (by reading the source; not reproduced). Closing it needs every spawner to pass its own pid.
- No graph build, typecheck, Linux or Windows run.
