# Landing of "waiting small": who calls the door, the real calls after it, the way back (1 January 2027)

## Order: everything switched off first, then one file
| Landing | Stages | Effect |
|---|---|---|
| 1 | `a-restart-is-supervised-through-the-door-role-stage` (7 files) with `a-waiting-command-waits-outside-stage` (18 files, three of them tests that no longer reach into the home folder) | the list of commands that may wait outside is EMPTY: every command waits in place as today |
| 2 | `waiting-outside-is-switched-on-stage` (1 file) | fills the list with the eight commands; only when every running Mac has all of landing 1 |

No native build, no graph stamp, no policy file. What changes already with landing 1: a restarted command ends its old kernel, and a grant that is taken over carries the start time of its new process.

### A Mac that has only a part of the texts
Slow Macs get files late and in any order. fast-landings asked what happens then, and the question prevented damage: in every text up to 80f87f6c the gate imported the new folder, and the gate is loaded live by the trampoline before EVERY command. A Mac with the new gate and without the folder could have started no `repo` command at all.

Now nothing that runs live imports the new folder (only a type, which is erased). A started command loads it late and hangs up a port on its process; gate, restart wrapper and memory preparation ask that port and work as before without one.

Trial `outside/half-states.py` in a copy: 50 states (each program file alone, all but each one, 20 mixtures by chance), 7 modules that run live in each: all load. Counter-check: a used import of a missing file in the gate breaks trampoline, memory preparation and sidecar pool, so the trial sees this fault. It shows loading, not whole commands.

**The full list before the rest.** A command goes outside only when its front door has said that it can wait outside (`SEMIO_HOST_QUEUE_DOOR`) and when gate, handover, memory preparation and restart logic each carry the mark `WAITS_OUTSIDE_V1`. Otherwise it waits in place. Two mixtures made this necessary:
- an old trampoline would have started a waiting command again every 30 s (found by reading);
- the old restart logic beside the new wrapper ended a waiting command with 1, without running it (found by `outside/half-commands.py`, about 13:00).

`outside/half-commands.py` runs a whole waiting command with the full list while each program file in turn is missing or old, then in 24 mixtures by chance. With the final program text (60d88e79…) 41 of 41 states are right, finished 14:19: 35 waited in place, 6 went outside once; each ran once, ended with its own 7 and left nothing behind. The trampoline and the kernel are stand-ins there; the real sealed door is shown only by the real calls.

The sealed kernel does import a new name from the supervision. With a part of the texts the promotion refuses the snapshot and the last good one keeps running (fast-landings' real would-promote refused exactly this pair at 13:25:15, for the missing export). Commands that demand today's text (`promotion.current`) refuse on such a Mac until the missing file is there, as with every half-arrived change today.

### The memory warden is asked outside too (found 14:49, shown and mended 14:55)
The preparation of a command asks the memory warden before it is admitted. In the texts up to 60d88e79 the small program outside did not, so a request the warden held back could get its memory there. Shown across real processes, red before and green after. The ticket (version 2) now says whether the request asks the warden. **The switch is only safe on top of `a-waiting-command-waits-outside-and-asks-the-warden-stage` 1b524003….** With the empty list the fault cannot occur. The 41 whole commands of 14:19 ran with the text before; they run again.

## Who calls the door
| Caller | How | What changes for it |
|---|---|---|
| the installed native `repo` (people, agents, `repo stage`, MCP tools) | starts `🚪️door/📜️script.ts` | nothing at the start; only a command that waits 30 s for room |
| sealed trampoline `🏛️sealed/🚦️trampoline` | `startImplementationV1`, starts the sealed door, keeps the restarts | reads two variables; loads the new module only when one is set |
| sealed door `🏛️sealed/🚪️entry` and `🚀️kernel` | starts the kernel | passes the supervisor on (`SEMIO_STALE_REEXEC_RELAY`) |
| promotion check `✅️verification/🏃️promote` | starts a candidate door once | nothing: no supervisor, no waiting command |
| `🪂️runs`, `🧹️cache-gc` status, launcher registry, dashboard, `🏎️bench`, `🧩️missing-half`, `🛗️zero-touch`, `🛰️plan`, `⌨️command/🌐️host` | name the script as data or start it like the native `repo` | nothing |
| `🚨️policy/🧭️entrypoints` | uses the restart wrapper directly | no supervisor, as before |

Found by searching the tracked code of `🧰️framework` and the top configuration files for the script's path and the seven functions. Callers outside the repository were not searched.

**Which commands can go outside:** `run`, `run-many`, `affected`, `test`, `units`, `cargo`, `exec`, `capacity run`. Nothing that talks over its input (MCP servers, `fleet mesh call --input=-`). Services that stay (`interactive-service`) wait in place, since they take over no grant: they serve while they stand in the queue, so nothing is lost by that.

### What each caller expects, and what stays the same
| Expectation | Before and after | Shown by |
|---|---|---|
| exit code of the command | passed through unchanged, also after waiting outside; a door that only asks for a restart ends with 75 INSIDE the chain, never towards the caller | `outside/real-command.py`: 7 |
| stop by Ctrl-C or SIGTERM while waiting | the command ends with 130 for Ctrl-C and 143 for SIGTERM, also while it waits outside; the run record names the memory warden only for 137 and 143 | test with real processes, both |
| its caller is gone | ends with 129 after a minute, only when its error output can no longer be written | `outside/dead-caller.py` |
| standard output | untouched; the waiting lines go to the error output as before, with ONE new line when it goes outside | trial output |
| process number | the one the caller started stays the same all the time | test |
| standard input | not read before the command starts; commands that read it are not in the list | policy list, test |
| started once | the command itself never starts twice: it leaves only before it has started | trial: ran 1 time |

Everything before the first request for room is done again after waiting, for example the reading of the inputs.

## Right after the landings
After landing 1 the last row of the table must still read `left outside: False`; `True` is expected only after landing 2.

1. **Hub:** `python3 -I outside/real-call.py` from the checkout root, as soon as the new door is promoted.

| Call | Before (10:16 and 10:36) | After landing 2 |
|---|---|---|
| `capacity status`, `--help`, `no-such-command`, `stage --help` | 0, 0, 1, 0 | the same |
| `capacity run -- echo` | 0 | the same |
| `cargo … -- metadata --no-deps` | 0 in 2 s, 2.5 MB out | the same |
| `land status`, `stage lock <stage>` | 0, 0 in 0.0 s | the same, **but this proves little: they answer in 0.0 s, so most likely without the door** |
| a command that has to wait | `left outside: False`, ended with 7 | `left outside: True` after about 32 s, 24 to 40 MB, ended with 7, ran 1 time, nothing left |

   For `repo stage` and `repo land` through the door, fast-landings' next real `repo stage test` and check are the proof; I have none of my own that is light enough.
2. **One running Mac:** `repo fleet run --on g1-m…` with a Cargo check and with `doctor`: both go through the door there. `repo stage` and `repo land` cannot be started on another Mac from here.
3. **Ten minutes later:** `waiters.json` of all Macs whose file is younger than five minutes, after landing 2, against the 66 calls and 12,046 MB of 11:32.

## What I would see if it goes wrong
| Sign | Meaning | What to do |
|---|---|---|
| a call ends with 75 and no result | a restart was asked for and nobody took it | way back |
| `exactGrantRequired`, "supplies 0 MB" | the grant came back and was not recognised | switch off, then way back |
| "cannot be taken over" again and again | grants are offered to the wrong request | switch off |
| a command ran twice | must never be | way back at once |
| more grants than commands in `capacity status`, held by a door for more than two minutes | an offered grant is not given back | switch off |
| waiting calls still hold 250 MB and more after ten minutes | the new door is not promoted there, or the kind is not covered | look, no way back |

## Way back
- **At once, one machine or one command, no landing:** `SEMIO_HOST_QUEUE_OUTSIDE=off` in the environment; the command then waits in place. It does not undo the first stage or the mend of the grant.
- **For all, quick, after landing 2:** `waiting-outside-is-switched-off-again-stage` (1 file, the list is empty again).
- **For all, everything back:** first `waiting-small-way-back-1-stage` (32597f1f…, the 14 old texts), then `waiting-small-way-back-2-stage` (c4f1c351…, 9 new files away). In this order, so that no text names a file that is gone. Laid from the texts kept in the stages and checked against their sums; script `lay-way-back-of-waiting-small.py`. Not tried in a copy.
- Grant and queue files keep their form. A program that waits outside at that moment starts the door again, which does not know the variables: it asks anew and loses its place.

## What the trials found that the first version got wrong
- Only the FIRST request could leave. `capacity run` asks twice (inputs, then the command), and the waiting calls of the Macs stand at the second.
- Going outside twice ended in a refusal. The cause is an old error of the gate that is live today: a grant taken over after a restart kept the start time of the process before, so it reads as the grant of a dead process and its memory can be given to others. Mended in stage 2 (`🎫️gate/🤝️handover`).
- Trials: `outside/real-command.py` (the real `capacity run` in a copy, also `--twice`), `outside/dead-caller.py`. Not tried: the sealed door itself, `cargo` (the largest group, 21 calls with five programs each; by reading the code it goes the same way, in three trials it did not get as far as asking), `run` and `exec` for real, a second Mac.

## Unsent work of others in the same files
g1-m02 has changed two of them (secured texts of 30 and 31 December; its sync is off, so nothing of theirs is replaced). Read in full: they mend something else and contradict nothing here.
- **Better in one point, g1-m02's gate text:** when a quiet grant cannot grow, live swallows the error and asks again at once; theirs says so and asks at most once per progress interval. That is theirs to send; it needs their message `upgradeRetry`, which live does not have, so it is not taken into the frozen stage.
- Their other text lets a command name its cores and ask for exactly the grant it stands in.
- Merged texts and a note for them: `for-g1-m02/`. Merged without a collision, not tried.

g1-m08 has older texts of three of the files; one place in `🚦️trampoline` collides and has to be merged there.

## Two questions of the coordinating session, 11:58, and what they found
- **A command that comes later than 120 s for its memory:** it lost its place. Now it brings its arrival time back (`SEMIO_HOST_QUEUE_SINCE`) and queues where it stood; at most three hours count, as for everybody. It then stays in the queue and does not go outside again for that request: a start that takes longer than an offer lives would lose the next one too and hold memory for nobody each time. So a request can lose one offer, not one after the other.
- **How many rounds outside:** 3 became 8. On the hub, of 1,180 commands with requests since 30 December 98 % made one or two, six more than three, the most seven.
- **Found beside them:** while the memory of the main request lies ready, a smaller earlier request works inside it, as a nested command does. Before, it waited beside it, and on a full machine a command with two requests could have gone outside again and again. The reading of the inputs is left out in that case.
- The rounds and the place belong to one process (`<rounds>.<process>`), so commands started by the command do not inherit them.

## What three tests did on everybody's Mac until now
- `🏛️sealed/🧪️tests/🚦️trampoline` entered itself into the REAL queue for memory of the machine it ran on and booked agent sessions in the real home folder. It also set a cancel timer twice; the second one struck in a later case and ended the whole test process with 130, sometimes.
- `🌡️host-capacity/🧪️tests/🚪️root-command` booked agent sessions in the real home folder.
- `🚪️door/🧪️tests`: the doors it starts looked after the real replica agent of the person who ran it, at most once a minute.
Mended in the stage: each has folders of its own. Green under the strict write lock with the stage and with live's program text (33, 21 and 16 cases each).

## Red with live's text too (not from these stages)
`🚪️door/🧪️tests/🚦️startup` (28 modules, 25 allowed), `🚪️door/🧪️tests/🤫️quiet`, `🚫️start-code/🧪️tests/🧭️imports` (one name not reviewed), `🌡️host-capacity/🧪️tests/🤝️handover` (strict schema, and scenario 7 expects a rule that has changed).
