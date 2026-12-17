# `repo capacity run` still lingering after its command ended (2026-12-11)

## Which code the installed binary runs
- `~/.local/share/semio/repo/g/dc5d12c9.../repo` (Dec 8) is only a launcher. It starts bun on the live `🚪️door/📜️script.ts`, which hands over to a sealed snapshot (`.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/56dd1668....json`, promoted Dec 10 22:00, loader `58c74fe1...loader.js`). That is the second bun in the process tree.
- Snapshot 56dd1668 is byte-identical to the live source for the files under `⌨️command`, `📜️script.ts` and `🚪️door` (decoded and compared). It contains the Dec 10 fix (`createCapacitySettleV1`, `processZombieV1`). The snapshot is rebuilt when a start finds the live tree drifted (or by explicit promotion), so a rebuilt binary is not needed.
- So the fix was running and did not help: it was never wired into the path that `repo capacity run` takes.

## Root cause
`capacity run` is a light command. `🚪️door/🟦️.ts` `runBuildDoorV1` answers it itself and calls `runCapacityCommandV1(args,{environment,write,onChildStart})`. It never reaches `📜️script.ts`, where Dec 10 wired `settle:createCapacitySettleV1()`. The Dec 10 test driver wired `settle` by hand, so no test saw the gap. In production the wrapper therefore had no terminal bound: `ports.exit(code)` only sets `process.exitCode`, and anything that keeps the event loop alive after the command (a leaked handle, timer or socket) holds the process, its capacity grant and its scheduler job until someone kills it.

Live evidence:
- Warden claim files of both stuck wrappers (`~/.cache/semio/host-capacity/warden/claims/3574855.json`, `3526097.json`, owner `scheduler-ticket`) were refreshed until about the kill (02:59:02 and 01:46:03). The scheduler job 8377920b was still `running` with a heartbeat at 02:56:13 and its runner process was alive, so the loop was alive and the process was not stopped or blocked.
- The two run records end with the cargo output (01:28:31 and 02:37:01), then 19 and 23 minutes of silence until the kill. No `[capacity] still alive ...` line was ever printed by any run (grep over `.cache/f/runs/*/output.log`), because no settle timer existed in this path.
- Run `3574785` shows `Error: exit 101` at 02:37:01. That is `appendTaskLogV1` writing the stack of the thrown `SharedCommandExitV1` into the task log, which is a hard link to `output.log`. So the command's status was known at that moment and the wrapper still stayed 23 minutes.
- Not the cause: `stdin` mode, output to a file, grandchildren holding the pipe, large outputs, joined single-flight runs, shared vs private scheduler store. None of these lingered, and every one left within 8-10 s through the real binary (`repo capacity run --memory=200 -- bash -c ...`, private `SEMIO_HOST_CAPACITY_DIRECTORY` and `SEMIO_SCHEDULER_DIRECTORY`). Waits of 20-40 min seen in `ps` today are real admission waits ("waiting ... host is swapping out too fast"), not lingering.

## Not established
Which handle keeps the loop alive after the command ended could not be observed (no stuck wrapper was caught live during about 20 min of watching, the processes of the incident were already killed). The terminal bound now ends it after 60 s with the command's status regardless, and prints `[capacity] still alive 60 s after the command ended / the run returned` naming the phase.

## Fix
- `🚪️door/🟦️.ts`: `BuildDoorPortsV1.settle?:()=>CapacitySettleV1`; `buildDoorProcessPortsV1()` sets `settle:createCapacitySettleV1`; the `capacity run` call passes `settle:ports.settle()` next to `onChildStart` (per `execute`, so a restart gets a fresh bound).

## Tests
- `🌡️host-capacity/🧪️tests/🏁️lingering-run/vectors.json`: 4 new cases with `entry:"door"` (leftover handle after success / failure 101 / SIGTERM, plus a normal wrapper that leaves by itself). `oracle.py` observes the same exits without a wrapper.
- New driver `📜️door-driver.ts` runs the real `runBuildDoorV1` with the real light loader and a private scheduler store (single-flight path, as in production); `🟦️.ts` picks the driver by `entry` and adds a test that the real door ports arm the bound.
- Result: lingering-run 14 pass / 0 fail (was 9 before the new cases); `🚪️door/🧪️tests` + `🌊️blocking-stdio` 27 pass / 0 fail. Without a settle in the door ports the door driver with a leaked handle stayed alive until the 40 s test timeout (rc 124). Run with `repo tools exec --light bun -- test ./<path>`.
- Because the production binary runs from a sealed snapshot, the fix reaches new wrappers once a start promotes the drifted tree; wrappers already running keep the old code.

## Touched files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/{vectors.json,🟦️.ts,📜️door-driver.ts}`
- scripts only: `🗑️generated/cap2-repro/*.sh|py|ts` (repro and watch helpers)
