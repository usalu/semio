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

