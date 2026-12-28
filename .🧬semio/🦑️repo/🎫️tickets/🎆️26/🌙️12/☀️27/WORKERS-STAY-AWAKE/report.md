# ☕️ Workers stay awake: report of 27 December 2026

Stage: `~/.local/share/semio/workers-stay-awake-stage` (13 files, based on the live tree). Not landed.

## What existed

- Nothing in the repo held a Mac awake. The `fleet-power` sidecar measures wall outlets; it is not about sleep.
- On g1-server the only holder was a terminal `caffeinate -dims` (process 44460, 58 hours old). Its `pmset` has `sleep 0`, `disksleep 0`, `displaysleep 10`: without that terminal the machine would not idle-sleep, but the display would go off after 10 minutes, and the lock delay is "immediate".

## Design

- New module `🌐️remote-execution/🛰️sidecar/☕️awake`. The `build-agent` sidecar looks every 15 s for `/usr/bin/caffeinate -dims -w <process of the replica service>` in the process table and starts it when it is missing.
- `-w` ends the holder when the replica service ends. The holder is not a child that dies with the agent, so an agent that restarts for new code leaves it running.
- Two overlapping agents may both start one; the next round keeps the lowest process id and ends the other. Terminal `caffeinate` processes are never touched.
- The result is checked against `pmset -g assertions`, not assumed: display, idle, disk and system sleep.
- Record: `origins/<origin>/awake.json` in the fleet store. `repo fleet status --section=hosts` gets a column AWAKE / WACH and the findings `not-awake` and `screen-locked` in English and German. The overview of `repo fleet status` shows the findings too.
- Settings: `SEMIO_AWAKE=off` in the service environment switches it off on one machine; times and commands are in the schema.
- Linux and Windows (g1-m04, g1-m05): state `unsupported`, "not implemented on its operating system".

Why the build agent and not `fleet-host`: the daemon starts `fleet-host` once and never reloads it, and it reads the list of sidecars only at its own start. Both would need a restart of every daemon. The build agent restarts itself for new code.

## What takes effect how

- By landing alone: everything in this stage, on each worker once it has received the files and its build agent has restarted for them.
- No native binary, install or change of `holds.json` is needed.
- Not reached by a landing: machines with sync off (they get no new files) and machines whose replica service or build agent does not run. The hosts view reports the live ones among them as "reports nothing about it".

## Proof on g1-server, without a landing

The staged module ran against the real replica service (process 50093), started by hand, not by the build agent:

- 02:40:51 holder 61841 started, all four assertions listed by `pmset`; `kill -9` at 02:40:51.
- 02:41:10 the next holder 62385 was started: 15 s after the kill by the one-second counter of the script, 19 s by the clock.
- After the test program ended, holder 62385 was still there. I ended it; the terminal `caffeinate` was not touched.

## Lock screen

No security or `pmset` setting was changed. Read on g1-server only:

| Setting | Value | Consequence |
| --- | --- | --- |
| Screen lock delay | immediate | locks as soon as the display sleeps or the screen saver starts; the held display prevents the idle case |
| Hot corners | only bottom right, Quick Note | none locks |
| Automatic log-out | not set | none |
| Automatic login | on, FileVault off | a restart needs no login |
| MDM | not enrolled | no lock by policy |
| Install macOS updates automatically | on | may restart the machine; automatic login brings it back |

These settings cannot be read on the workers: the fleet mesh has no verb for them. After the landing the finding `screen-locked` names a worker that shows the lock screen. Then the setting can be looked up on that machine with:

`sysadminctl -screenLock status; defaults read com.apple.dock | grep wvous; defaults -currentHost read com.apple.screensaver`

## The missing machines: is it sleep?

| Machine | Measured | Sleep? |
| --- | --- | --- |
| g1-m12 | awake, answers the mesh. Its replica service fails at every start: `exact declared managed workspace generation path required` (183 runs). Last host record 22 December 05:55 | No |
| g1-m13 | last record 25 December 19:18; SSH now says "Host is down". g1-m17 booted at 19:22 and g1-m14 at 19:34 that evening | Unknown. A restart from which it did not return is my guess |
| g1-m04 | Linux. Last record 24 December 11:53 | Unknown; `caffeinate` does not exist there |
| g1-m05 | Windows. Last record 25 December 14:28 | Unknown; `caffeinate` does not exist there |

`pmset -g log` on g1-server has no "Entering Sleep". The sleep logs of the workers cannot be read through the mesh.

This duty cannot help g1-m12: without a replica service nothing runs there.

## Overlap with waiting packages

No file of this stage is in `5a7-2-stage`, `common-batch-7-stage`, `serve-last-good-stage` or `cache-auth-stage`.

## Tests

All in the overlay of the stage on g1-server, one after another, load about 65.

| Check | Result |
| --- | --- |
| `☕️awake/🧪️tests/🟦️.ts` (Python oracle with `jsonschema`, two agents at once, real `caffeinate` killed with SIGKILL) | 30 pass, on the final code |
| hosts `☕️awake.test.ts` (with Python oracle) | 11 pass |
| hosts `🟦️.test.ts` | 58 pass |
| hosts `🔇️receive-only.test.ts` | 6 pass |
| hosts `📇️summary/🧪️tests/🟦️.test.ts` | 1 pass |
| `🛰️sidecar/🧪️tests/🔒️role-closures` | red: 29 unknown reads, none from this stage. The same run on the live tree got no result (see below), so "red before this stage" is inferred: the agent already loaded both modules that `awake` loads at run time |
| `repo stage typecheck` | exit 1: 5 errors in `🪂️sealed-fallback/🧪️tests/🟦️.ts` and `🖥️hosts/🧪️tests/📇️summary.test.ts`, not in this stage. The live tree has the same 5 errors at the same places |

By its description the type gate of a landing only refuses errors the live tree does not have. I read that; I did not run `repo land check`.

## Not tested

- The duty inside a real build agent, and the roll-out to a worker.
- `repo land check`, the suite law and the full test selection of the landing.
- A Mac that really sleeps or locks; the lock screen is only tested with sample output.
- A MacBook on battery or with a closed lid. macOS documents that `-s` only works on mains power.
- Linux and Windows beyond the state `unsupported`.

## Landing

`repo land ~/.local/share/semio/workers-stay-awake-stage --rebase --language=en`

It touches the build agent, so every build agent restarts once.

Check afterwards: `repo fleet status --section=hosts --language=en`. The column AWAKE should turn to `yes`; the terminal `caffeinate` can stay until then.

## After the rollout

1. `python3 -I after-rollout.py` in this folder (reads only the fleet store, runs on g1-server). It prints AWAKE per origin and three lists: the terminal `caffeinate` may be closed, must keep running, not judged. A worker gets on the first list after 60 minutes of `held` with fresh records, counted from the start of its running build agent. It also names workers with a lock screen and Macs that may have a battery. By the published models every reporting Mac worker is a Mac mini (`Mac16,10`), except g1-m01 (`Mac18,5`, power source unknown).
2. `repo fleet status --section=hosts --language=en` must show the same states.
3. Kill test under the real build agent, on g1-server: end the holder named in `awake.json`; within a minute the record must name another holder and `starts` must be one higher.
4. A kill on a worker is not possible from here: no verb of the fleet mesh ends a single process. Someone at a worker can run `pkill -f 'caffeinate -dims -w'`; it does not match the terminal `caffeinate -dims`. The same change of holder and `starts` then shows in the table.

The list says that the service holds the Mac awake. Whether a terminal `caffeinate` runs on a worker cannot be read from here.

## Settled: the 29 role-closures entries do not come from this work

- Control run through `repo stage test` on the live tree of 28 December, 04:06 (one unchanged file staged): red with 30 entries, the same 29 and one more.
- That live tree already contained the awake module, so the run alone does not prove the age of the 29. The imports do settle the cause: of the 248 files that the awake module loads directly or indirectly (type imports counted too) none is among the files with an entry.
- The new entry is `🏥️compile-health/💪️fitness/🟦️.ts :: compiler.definitions.Policy.const.relief.criticalHostFreeBytes` (line 13). That file was changed on 27 December at 10:51, after the run with the 29 and not by this work.

## Correction of 28 December: `sync: false` does not mean that sync is switched off

`after-rollout.py` read `origins/<origin>/attest.json`, field `sync`. The daemon also writes `false` there when the last snapshot of its loop is older than 30 s, so while one turn of the loop takes long (`SNAPSHOT_STALE_MILLISECONDS`, `🔁️replica/🏃️daemon/🛡️fleet/🦀️.rs:166`). Read at 00:35: g1-m11 and g1-m18 were publishing, with last turns of 443 s and 251 s; g1-m22 was applying, last turn 349 s. g1-m21 changed from `true` to `false` within minutes.

A pause is named by `activity.json`, field `stage`: `sync-paused`. Only g1-m12 says that. The script now shows `paused` or `late`.

What people see:

- `repo fleet status --section=hosts` names sync only for the hub (`hub-sync-off`), with the text "off, parked, rebaselining or lagging". Not wrong for workers, because it says nothing about them.
- `repo fleet status --section=workers` has the text "sync off" for such a worker (`workers.tree.verdict.off`). It was not shown today, because this machine attests no view to compare with.
- The fleet verdict puts such a worker under `off`, "sync is off, not compared", and leaves it out of the agreement (`🩺️attest/⚖️fleet/🦀️.rs`, `🩺️attest/🟦️.ts:721`).

Agreed with the main session as a stage of its own, after the landing and its checks, without touching the daemon:

- The workers section and the fleet verdict read `activity.json` and say `busy` or `paused` instead of `off`.
- A busy worker is named as "behind, last turn N s" and not left out silently.
- "The fleet agrees" is only said when every live worker was compared or is named.

After that: the awake duty for Windows and Linux.

## Live since 28 December, 00:56:16

g1-server, under its real build agent (`kill-test.py`, service 78188):

- 01:00:51 the build agent restarted for the new code; 01:01:12 it started holder 89750; 01:01:17 `held`.
- 01:01:47 holder 89750 ended with SIGKILL; 01:01:50 holder 91735 `held` with all four assertions, `starts` 1 -> 2. The 2 s are luck of the 15 s rhythm.
- The terminal `caffeinate` was not touched.

## The gap at a restart of the service (28 December, g1-server)

- 02:17:10 the boot stage ended the replica daemon ("the watchdog of the daemon fell silent", exit 137). The awake duty is not the cause.
- The holder ended with the service (`-w`). The next build agent started the next holder at about 02:20:46. For about 3.5 minutes only the terminal `caffeinate` held this Mac.
- On a worker without a terminal `caffeinate` the display could go off in such a gap; with the lock delay "immediate" that locks the screen. Not measured.

Repair: stage `~/.local/share/semio/awake-without-gap-stage` (8 files: the awake module, and the hosts view with its test without the state `no-service`). The holder is `/usr/bin/caffeinate -dims -t 1800`; the agent starts the next one after 10 minutes and ends the older one a round later. A restart of the service leaves no gap. When the service is stopped for good or removed, no agent starts the next holder and `caffeinate` ends itself, 20 to 30 minutes later. No keeper process is needed for that, which could itself be forgotten. A restart of the Mac still has a gap until the build agent runs.

Until this stage is live on a worker, its terminal `caffeinate` must stay open.

Two more faults found in the table of 03:20 and repaired in the same stage:

- g1-m22 said `no-service` for 26 minutes and more, although its build agent and its daemon run: the duty did not find the process of the service, the reason cannot be read from here. The duty no longer asks for the service: while the agent runs, the Mac is held.
- `sinceMs` began anew with every start of the build agent, about once an hour, although the same holder ran on. The next agent now carries it on.

`taken-back.py` asks one question: the state `no-service` with its text goes from the hosts view. Intended, because the duty has no such state any more.

While the stage rolls out, the hub reads the records of workers with the older code as "reports nothing", because the record no longer has the field `service`.

Checks of `awake-without-gap-stage` on 28 December, all on the final text of 03:22: `☕️awake/🧪️tests/🟦️.ts` 31 pass (with the real `caffeinate`: outlives a killed agent, ends by itself without one); fast type check exit 0, no new and no old errors. The official `repo stage typecheck` did not run. Hosts `☕️awake.test.ts` was first red (8 pass, 3 fail): its sample records still had the field `service`. Corrected as the eighth file of the stage; then at 04:47 11 pass, and hosts `🟦️.test.ts` 58 pass.

## `awake-without-gap-stage` live since 28 December, 05:21:05

g1-server, under its real build agent (`kill-test.py`):

- 05:24:12 the agent restarted for the new code; its holder 13935 (`-t 1800`) ran from 05:24:19 beside the old holder 9614 (`-w 92059`), which stays until the next restart of the service. No gap.
- 05:25:55 holder 13935 ended with SIGKILL; 05:25:57 holder 21831 `held` with all four assertions, `starts` 1 -> 2. During this test the old holder also held the Mac.
- For the first minutes the old agent, still finishing its jobs, wrote the same record in the old form in turns with the new one. The table can jump between both forms until it has ended.
- The first run of the test ended itself before the kill, because it read the record of the old agent. No process was ended by it.
- Regular renewal seen on g1-server: 05:36:09 holder 77497 beside 21831, which ended at 05:36:26; 05:46:13 holder 26697 beside 77497, which ended at 05:46:29. `sinceMs` went on over a restart of the agent.

## Repair "busy or paused instead of off": what it touches (read on 28 December, nothing changed yet)

The verdict is written three times, each with `off` counted as agreement:

- `🤝️shared-worktree/🩺️attest/🟦️.ts` `judgeFleetV1` (commands and fleet status in TypeScript), oracle `🩺️attest/🧪️tests/🐍️.py`
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/🩺️workers/🌳️trees/⚖️judge/🦀️.rs` (fleet status in Rust)
- `🤝️shared-worktree/🩺️attest/⚖️fleet/🦀️.rs` `judge_fleet`, called by the replica daemon (`🏃️daemon/🛡️fleet/🦀️.rs:127`)

Plan: the first two take the activity records and say `busy` (with the time of the last turn) or `paused`; "agrees" needs every live worker compared or named. The third stays as it is, because the daemon is not to be touched; the new cases get a fixture file of their own, which it does not read.
