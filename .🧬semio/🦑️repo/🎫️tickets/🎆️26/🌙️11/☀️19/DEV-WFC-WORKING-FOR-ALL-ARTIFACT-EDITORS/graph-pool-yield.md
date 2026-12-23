# Owner pool yields per waiting request

Module paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. `P` is `🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool`.

## Causes (both verified)

1. `ownerPoolSizingV1` judged the SUM of all waiting megabytes (`foreground.waitingMegabytes`). With many waiters the sum exceeds the drained room, so none counted and the pool kept running.
2. `ownerPoolSurvivorsV1` counted every registry record whose pid is alive, also when the system had given that pid to another process. Here 7 phantom children (sharedfilelistd, AppleSpell, a shell, the pool sidecar itself, ...) were added to the `children` input. With (1) fixed, this phantom room kept the pool at 0.

## Change

- Input: `foreground.waiters`, `waitingMegabytes`, `oldestWaitMilliseconds` are replaced by `foreground.waiting: OwnerPoolWaiterV1[]` (`megabytes`, `waitedMilliseconds`, `top?`), in the gate's service order. No compatibility layer. The "unknown size" case no longer exists.
- Memory rule: any request older than `yieldAfterMilliseconds` that does not fit now but fits the drained room makes the pool yield. Held memory is the set that fits the drained room, taken in order.
- Top class: a top request's megabytes are added in front of everything behind it. A top request that does not fit even drained ends the walk.
- Cores rule: unchanged in meaning (all waiting requests together fit the room, no idle core, oldest waited long enough). My first install had made it per request; observation showed this held the pool at 0 for any small fitting request, so it was corrected.
- Mapper (`ownerPoolHostOfV1`): lists requests one by one, install requests as top, aged batch as interactive, `orderHostWaitersV1` order; the read's farm and lent requests have waited 0.
- Survivors: a record counts only if the process start time equals the recorded one (as the reaper already does).
- Pressure, `ask.alone`, retained reservation, swap, policy numbers: unchanged.

Limitation: requests the gate's light lane could start past a stuck top request are also treated as behind it, so they never drain the pool.

## Files

- `P/🟦️.ts`, `P/🏃️runner/🟨️.mjs`, `P/🪦️reaper/🟦️.ts`
- `🌐️remote-execution/🛰️sidecar/🏊️pool/🟦️.ts`
- tests: `P/🧪️tests/{🟦️.ts,🎚️lanes,🧮️shared-budget,🧭️fleet-schedule,🎛️one-budget,🪦️reaper,🧫️fixtures/{🔣️.json,🐍️oracle.py}}`, `🌐️remote-execution/🛰️sidecar/🧪️tests/🏊️pool`, `🌡️host-capacity/🧪️tests/🖥️host-matrix`

## Tests

- Real tree, bun, one file at a time: 24 files, 148 pass, 0 fail (baseline before the change also green).
- TypeScript equals the Python oracle on all fixture cases. 13 new cases: observed queue, one, many, never fits, below yield time, young plus never fits, stuck top, fitting top, behind young top (fits / does not), cores (not all fit / all fit / live queue without children).
- Old code against the first 11 new cases (old sum/max input built from the list): fails 0 (observed), 2, 5, 9, 10. Case 10 encoded the wrong first cores rule and was corrected afterwards to the old behaviour. The other cases guard unchanged behaviour.
- Reused-pid law fails on the old survivors function (1 instead of 0).
- Not run: cargo, builds, typecheck, Windows, Linux.

## Observation (this Mac, 16 GB, times local)

- 19:36:15 pool sidecar restarted on the first version: 3 children (about 1.3 GB) went to 0; a waiting 6600 MB cargo build started about then. Restart and decision coincide, so the start is not proof of cause.
- 19:37-19:52 pool stayed at 0; 6 to 8 requests waiting. This was partly the two defects above (per-request cores rule, phantom survivors).
- 19:52-19:55 the queue fell from 7 to 4 (several large builds started).
- 19:55-20:05 status `target 0, reason waiting` with no child process (phantom survivors).
- About 20:05 restart on the final code: pool pulls with 0 to 1 children, target 1 to 5, reasons `starting` and `nothing-fits`. Builds still wait (7 at 20:08, 446 MB spare). I did not see the final code drain the pool for a fitting request live; only tests show that.

## Open

- `os.cpus()` in bun 1.4.2 returns frozen times here, so idle cores are never measured (reported as a blocker). Not changed.
- Stale child records stay on disk; they are now ignored.

## Undo

From the repository root: `patch -p1 -R < "<this folder>/graph-pool-yield.patch"` (dry run succeeded). The sidecars restart themselves. Undo restores both defects.
