# 🗃️ The store writer test drives its own time

Stage: `~/.local/share/semio/store-writer-test-drives-its-time-stage`, sum `d99e59fe171ab1ec5fd2f11707e3400ba5baae2dbd6302e5ffdd23534e2a8332` (2 files).
**Lands after `restart-keeps-its-proof-stage`**: the base of `🚦️ready/🟦️.ts` is that stage's text (`0b5262b0…`), not the live one.

## Cause
The test measured real time: deadlines of 60 and 45 ms on real timers, sleeps of 20–90 ms, races of 250/750 ms, a 100 ms lag limit.
A good write slower than its deadline was given up (ENOENT); case 4 also depended on the real probe deadline and verdict age of the store gate.

## Change
- Writer: ports `setTimer` / `clearTimer`, default as before (`setTimeout`, unref'd).
- Status record: port `storeGate`, default `storeGateV1` (same shape as in `createReadyPortsV1`).
- Test: timers advanced by the test, writes held by gates, every wait is for an event, attempts counted through the timers they arm. Nine cases, no limit raised.
  Case 3 bounds the writer's processor time (user plus system, `process.cpuUsage()`, from the calls to the end of the held phase, after one warm-up round) below 100 ms.
  Added: the deadline asked for is 60 and does not expire at 59; the real default timer expires; no timer is left; the status burst is two renames; no further attempt while both slots are held.

## Proof (mirrors, held stage below)
| run | result |
| --- | --- |
| new test | 9 pass, exit 0 |
| old test, writer's `mkdir`/`writeFile`/`rename` delayed 90 ms | 4 fail of 9 (ENOENT and timeouts), exit 1 |
| new test, same delay, 10 runs | 9 pass each, exit 0 |
| `🚨️status-invalid`, `💓️liveness` against the new writer | 1 and 4 pass, exit 0 |

The machine's own load was 48–68 throughout. The event-loop stall preload used on an earlier version is not used here: it burns processor time inside the test process, which case 3 now counts.

## Processor time of case 3 (ms, limit 100)
| condition | ten runs |
| --- | --- |
| no delay, whole file | 2.4 1.5 1.7 4.1 2.7 1.4 1.7 1.7 1.8 2.2 |
| no delay, case alone | 1.5 1.9 1.7 1.4 1.9 2.1 2.5 2.7 1.5 3.0 |
| delayed writes, whole file | 2.5 2.8 2.1 2.1 3.0 2.3 2.5 2.9 2.4 2.3 |
| delayed writes, case alone | 4.2 2.5 4.2 4.0 2.4 3.6 3.7 2.6 3.3 3.1 |

"No delay" is not an idle machine: the load was 53–55.

Spin after `write()` has returned (case 3, break in the writer):
- 150 ms of **processor** time: red 5 of 5 (measured 153–157), exit 1.
- 150 ms of **elapsed** time: red only when the machine gives the spinner at least 100 ms of it. 3 of 3 red (135) at one time, 0 of 5 (21–81) at load 59. This is what "other programs' load does not count" costs: a spin bounded by the clock does less work on a busy machine.

## Counter-proof (one break each, exit 1)
| case | break | red by |
| --- | --- | --- |
| 1 newest pending | keep the oldest pending text | assertion |
| 2 refused rename | no direct fallback | assertion |
| 3 held writes | publish inside `write()` | assertion |
| 4 status and mirror | writer path alters the text | assertion |
| 5 Python model | keep the oldest; drop writes while busy | assertion |
| 6 never settles | no deadline; default timer never fires | test timeout |
| 7 expired private write | await the expired attempt | test timeout |
| 8 late rename | keep the temporary file; fallback after expiry | assertion |
| 9 bounded custody | no limit per file | assertion |

A writer that hangs on an event is red at the runner's test timeout.

## What still uses real time
- Case 6 lets one 1 ms real timer expire, to pin the default port; only that it fires counts.
- `turn()` is a zero timer, used for order only.
- The runner's per-test timeout: real files and one Python process must finish within it.
- **Open**: a synchronous wait that needs no processor time (synchronous sleep, `Atomics.wait`, a blocked synchronous file call). Case 3 cannot see one of bounded length after `write()` has returned, by order of events or otherwise: it only makes everything later.
  One that never ends stops the whole process, and bun's per-test timeout cannot cut it (checked: `Atomics.wait` with a 1 s test timeout ran until an outer 15 s alarm), so only the runner's outer limit ends it.
- Processor time is that of the whole test process, so compiling and garbage collection count; the warm-up and the margin (under 5 ms measured) cover them.

## A flake found and removed
The first version of case 3 required an empty folder right after `write()`. Under load the writer's asynchronous `mkdir` or temporary file can get there first (4 of 10 and 3 of 10 runs without delay).
It now requires that no **target** file exists, which the held rename guarantees.

## Not run
Typecheck, the other readiness tests, Linux and Windows, `repo stage`, the hub queue. Nothing landed.
