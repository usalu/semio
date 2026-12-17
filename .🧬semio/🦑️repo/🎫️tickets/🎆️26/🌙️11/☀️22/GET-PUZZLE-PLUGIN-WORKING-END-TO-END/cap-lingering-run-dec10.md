# `repo capacity run` lingering after its child exited (2026-12-10)

## Evidence
- Run records under `.cache/f/runs/`: `20261210T140647864Z-2149892-6w3b52` (python3 `wsp-check-wasip2.py`, finished 0) wrote its last output at 18:13:45 and ended at 18:28:56; `20261210T141728684Z-2176553-43jy8x` (python3 `brw-check-browser-core.py`) printed its final SHA at 18:11:37 and stayed until it was killed at 18:13:45 (state `cancelled`, 143). `20261210T144350799Z-2220336-ljqtv1` (native lane) printed only `Queued in the scheduler at position 1` for 30 min.
- Scheduler journal (`~/.cache/semio/scheduler/log.ndjson`): the job of the first run heartbeated until 18:28:44 and completed at 18:28:55. A heartbeat only runs while `work()` (the wrapper's `run`) is still inside the scheduled job, so the wrapper stayed in the job about 15 min after its command's last output. While such wrappers sit in the job they keep their scheduler reservation (5000 MB each of 12679 MB), which is why a third run sat at queue position 1 after it was "admitted".
- The grandchild and SIGTERM cases themselves are already handled by the relay (`⌨️command/🌊️relay`, 500 ms drain, 5 s ceiling, vanish poll); manual runs with `sh`/`python3` children that leave `sleep` grandchildren (same group, own session, detached stdio) or die by SIGTERM leave in 5 s.

## Root cause
1. The documented terminal bound of the wrapper, `createCapacitySettleV1` (`⌨️command/🏁️settle`, "a normal wrapper leaves within a second ... leaves with the status of its command after 60 s"), was dead code: the test driver passed `settle` into the context, but `CapacityCommandContextV1` had no such field, `run` never called `exited`, `runCapacityCommandV1` never called `returned`, and the production entry (`📜️script.ts`) never created one. Anything that keeps the wrapper alive after the command's status is known (a leaked handle, a release / learn / ledger / scheduler-complete step that does not return, a descendant that ends the relay late) therefore had no bound at all. The existing test `repo capacity run leaves with the command's status when a leftover handle keeps it alive` was failing (60 s timeout, exit null) before this change.
2. The relay's safety net for a missing `exit` event (`processExistsV1`) used `kill(pid,0)`, which succeeds for a zombie, and ignored `child.exitCode`/`signalCode`: a child that is dead but not reaped, or whose status the runtime knows without having emitted `exit`, kept the wrapper (and its grant and scheduler job) alive forever.
3. The orphan notice (`a background process still holds the output pipe`) went to the process diagnostic stream instead of the stream the relay was given, so the grandchild test could not see it.

## Fix
- `⌨️command/🟦️.ts`: `settle?:CapacitySettleV1` in `CapacityCommandContextV1`; `run` reports `settle.exited(status)` right after the relay returns (before grant release and scheduler completion); `runCapacityCommandV1` reports `settle.returned(status)` (or `returned(1)` on a thrown fault) for `capacity run`.
- `📜️script.ts`: the `capacity` dispatch creates `createCapacitySettleV1()` (60 s bound, unreferenced timer, prints one bilingual line and exits with the command's status).
- `⌨️command/🌊️relay/🟦️.ts`: new `processZombieV1` (`/proc/<pid>/stat` state `Z`/`X`), `processExistsV1` treats a zombie as gone, the vanish poll settles with `child.exitCode`/`signalCode` when the runtime knows them, and the orphan notice is written through the progress sink to the relay's own stderr stream.
- `🧪️tests/🌊️blocking-stdio/🟦️.ts`: the slow-consumer test gets its 60 s timeout (it needs more than the 5 s default by construction).

## Tests
- New language-agnostic vectors `🌡️host-capacity/🧪️tests/🏁️lingering-run/vectors.json` (6 cases: success / failure / SIGTERM, each with and without a grandchild holding the output, plus the leftover-handle terminal path after a success and after a SIGTERM), `oracle.py` (observes the same exits without any wrapper) and `🟦️.ts` (drives the real `repo capacity run` driver, compares with the vector and with the direct run, bounds the time, checks the diagnostics), plus three relay unit tests (zombie predicate, zombie without exit event, known `exitCode` without exit event).
- Before: `blocking-stdio` 10 pass / 3 fail (leftover handle 60 s timeout, orphan notice, slow consumer 5 s). After: `blocking-stdio` 13 pass / 0 fail, `lingering-run` 9 pass / 0 fail, `cancellation` + `nested` 8 pass / 0 fail.
- Run with `repo tools exec --light bun -- test ./<path>`.

## Limits
The exact post-exit step that blocked the 2026-12-10 wrappers could not be observed after the fact (the processes were killed before inspection). The terminal path now bounds every such step to 60 s after the command's status is known; if it fires, the line `[capacity] still alive 60 s after the command ended / the run returned` names the phase and finally pinpoints the culprit. A wrapper whose command never ends is not covered (by design).

## Touched files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🌊️relay/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📜️script.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts`
- new: `🌡️host-capacity/🧪️tests/🏁️lingering-run/{vectors.json,oracle.py,🟦️.ts}`
