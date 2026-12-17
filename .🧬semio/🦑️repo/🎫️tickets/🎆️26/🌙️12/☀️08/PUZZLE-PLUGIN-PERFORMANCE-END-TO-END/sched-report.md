# Lane sched: grants outliving their command

## Findings
- Implementation: TypeScript `capacity run` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts` (`run`), scheduler client in `…/🗓️scheduler/🎟️ticket/🟦️.ts` (`runScheduledV1`), tick in `…/🗓️scheduler/⏱️tick/🦀️.rs` and `…/💾️store/🟦️.ts`.
- The two ledgers are independent by design. The scheduler job (reservation, "running") is released only when the runner process completes the job via `complete`. The capacity grant is released when `withHostCapacityV1` returns. `repo capacity status` therefore showed 1 running while the scheduler still listed 3.
- The scheduler already reaps a runner whose process is gone (`Owner::Gone`, `deadOwnerGraceMilliseconds`). A runner whose process is alive keeps heartbeating (timer in `runScheduledV1`) until its `work` promise settles, so any wrapper that never settles holds the scheduler job indefinitely (bound only by the heartbeat, which never goes silent).
- Wrapper wedge found: `awaitBlockingStdioExitV1` (`⌨️command/🌊️relay/🟦️.ts`) resolved only from the child's `exit`/`close` events. If the child process is killed (warden SIGKILL or SIGTERM of the tree) and the event is not delivered, the wrapper has no children and waits forever: it neither releases the grant, nor completes the scheduler job, while its timer keeps heartbeating. This matches the incident (alive wrapper, no children, job running 25-44 min).
- Not proven: the incident's exact trigger could not be reproduced (the scheduler journal was compacted at 00:18:21 when the coordinator SIGTERMed the 9 wrappers; no earlier events remain). Other hang points before the child starts (disk wait, gate wait) were read and are cancellable and re-register their waiter.

## Fix
- Relay now polls the direct child's pid (`RELAY_VANISH_POLL_MILLISECONDS_V1`, 1 s, unref'd timer). If the process no longer exists while no `exit` event arrived, the relay settles as `SIGKILL` through the normal drain path (`processExistsV1`; `EPERM` counts as existing). The wrapper then exits, releasing grant and scheduler job via the existing `finally` paths.
- Tests (in `🌡️host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts`): a ghost child with a reaped pid and no events settles with `SIGKILL`; a live child is still awaited.
- Run: `repo tools exec --light bun -- test <abs path>`; the two new tests pass.

## Pre-existing failures in that file (fail with and without my change)
- "the relay returns the child's exit when an orphaned grandchild holds the pipes" (no "background process" diagnostic in the sink).
- "repo capacity run leaves with the command's status when a leftover handle keeps it alive" (driver killed after 60 s, code null).

## Open for a coordinator
- Scheduler-level backstop for an alive but wedged runner (e.g. ticket carrying the wrapped child pid so the tick can reap a running job whose child is gone) needs a schema change in `🗓️scheduler/🧬️schema/🔣️.json` plus the Rust store/tick; not done here (shared framework, both languages).
