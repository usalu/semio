# Worker liveness watchdog

Evidence: [worker-freeze-2026-12-13.md](worker-freeze-2026-12-13.md). The userland of three macOS workers wedged (I/O behind userspace disk images served by `diskimagesiod`) while the kernel stayed up for 19 h, and a person had to cut the power. A separate effort removes disk images from the build path. This is the defense in depth: any future userland wedge on macOS, Linux or Windows recovers without a human within minutes and leaves evidence.

## Design

One root-level service per machine, outside the worktree and outside every disk image or network mount (program in `/Library/Application Support/semio/watchdog`, Linux `/usr/local/libexec/semio-watchdog`, Windows `C:\ProgramData\semio\watchdog` with an administrators-only ACL), so no replicated file and no stalled mount can stop it.

- macOS LaunchDaemon `tech.semio.fleet.watchdog` (`StartInterval` 30 s), Linux `semio-fleet-watchdog.service` (oneshot, `TimeoutStartSec=120`) plus `.timer` (30 s), Windows SYSTEM task `semio-fleet-watchdog` (a one-minute time trigger starts it after boot and revives it, the script loops every 30 s).
- Probes, all at once, each in a child with a hard 20 s limit that is killed and never waited for: `exec`, `home`, `worktree`, `state` (create, fsync, delete in the boot-program directory of the worker), `ssh` (the `SSH-` banner of the configured sshd port, so an accept path that is wedged behind a completed TCP handshake fails). Every probe except `exec` counts only after it succeeded once (marker file), so machines without sshd or worktree never reboot for them. No tick counts within 600 s of the boot (no boot loop).
- Decision (`none`, `evidence`, `detach`, `reboot`, `rate-limited`): 5 failed ticks in a row spanning 300 s give `evidence`; the next failed tick `detach` (macOS `hdiutil detach -force`, never images below `/System/`); 180 s later still failing `reboot` (`shutdown -r now`, `reboot -q` after 60 s); at most 3 reboots per 6 h, then one `rate-limited` (evidence again, stays up) and a reboot when the window frees a slot. A good tick resets the episode.
- Evidence: `/Library/Logs/semio-watchdog/<UTC>-<action>/` (newest 20, each file cut at 4 MiB, each command bounded to 20 s): `ps -axo pid,ppid,stat,wchan,...`, `hdiutil info`, `vm_stat`, `mount`, `df`, `top`, `pmset`, `log show` (3 min), `sample` of up to 3 `U` processes; Linux `dmesg`, journal, `/proc` pressure, `/proc/<pid>/stack` of `D` processes; Windows processes, volumes, disks, listeners, System events. `decisions.log` (en and de, rotated at 1 MiB) and `state/heartbeat`.
- macOS provisioning also runs `pmset -a autorestart 1`; the sleep settings stay.
- Off switch: file `<state>/disabled`.
- Policy declared once: `🗺️topology/🐕️watchdog/🔣️.json`, schema `🧬️schema/🔣️.json`. The decision is implemented in `🐚️.sh` (macOS, Linux), `🔵️.ps1` (Windows) and `🟦️.ts` (tests, tooling) and all three answer the steps of `🧪️tests/🔣️.json`; a Python oracle (`🐍️oracle.py`, standard library only) replays the same fixture, and `plistlib` parses the LaunchDaemon plist. Ajv and the repo validator check policy and fixture against the schema.
- Service definitions come from `repo topology worker-service --part watchdog-*` (`workerPartsV1` merges `watchdogPartsV1`). `sealCompanionsV1` carries the three watchdog files so the kit and old checkouts get them.

Known limits: the sh program cannot detect a wedge of `fork` itself (the Linux unit has a start timeout, launchd only starts the next tick after the previous ended); a Rust twin that calls `reboot(2)` directly is the next step and was not built here (no builds). The Windows program and provisioning step could not be run on this host (no PowerShell 7): the Windows tests skip here.

## Files changed

- New: `🗺️topology/🐕️watchdog/{🔣️.json,🐚️.sh,🔵️.ps1,🟦️.ts,🧬️schema/🔣️.json,🧪️tests/{🟦️.ts,🔣️.json,🐍️oracle.py}}`.
- `🗺️topology/🟦️.ts` (`workerPartsV1` adds `watchdog-*`), `🗺️topology/🥾️provision/🐚️.sh` (`--watchdog-only`, `--plan`, identity inference, step 6c, `watchdog_install`), `🗺️topology/🥾️provision/🔵️.ps1` (`-WatchdogOnly`, `-Plan`, step 8c), `🛡️resilience/🟦️.ts` (companions), `🗺️topology/🥾️provision/🧪️tests/🟦️.ts` (fixture build), `🗺️topology/⌨️command/🟦️.ts`, `🗺️topology/📖️texts/🔣️.json` and `🗺️topology/🧪️tests/🟦️.ts` (preflight check `watchdog`, en and de), `🗺️topology/🧪️tests/🔵️.ts` (Windows harness expectations), `README.md` (section "Liveness watchdog", en and de).

## Operator command (once, needs root or an elevated shell, no arguments)

The group, the origin and the account come from the machine itself: `<worktree>/.cache/f/machine.json` (else `origin.json` of the mesh directory), `--user`, else the sudo caller, else the console owner; the sshd port of the probe is the `Port` of the mesh `sshd_config` (22977 here). Given ids must equal the identity of the machine. `--plan` runs without root and writes nothing.

- macOS: `sudo bash "$HOME/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh" --watchdog-only`
- Linux: `sudo bash "$HOME/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh" --watchdog-only`
- Windows (elevated PowerShell): `powershell -NoProfile -ExecutionPolicy Bypass -File "C:\semio\🧰️framework\🛍️products\🦑️repo\🔨️modules\🤝️shared-worktree\🗺️topology\🥾️provision\🔵️.ps1" -WatchdogOnly`

Read the evidence: `ls /Library/Logs/semio-watchdog` and `cat /Library/Logs/semio-watchdog/decisions.log`. `repo topology preflight` warns `liveness watchdog: watchdog not installed (no heartbeat)` with this command on every machine without a fresh heartbeat (a container is skipped).

## Verification on g1-m01 (healthy host, no root)

- `bash 🐚️.sh --watchdog-only --plan` as the normal user: identity `g1` / `g1-m01` from `machine.json`, account `ueli`; plan lists `/Library/Application Support/semio/watchdog/{watchdog.sh,policy.json,watchdog.conf}` (`home=/Users/ueli`, `sshPort=22977`), state `/var/db/semio-watchdog`, evidence `/Library/Logs/semio-watchdog`, LaunchDaemon `/Library/LaunchDaemons/tech.semio.fleet.watchdog.plist` every 30 s, `pmset -a autorestart 1`, probes `exec,home,worktree,state,ssh`.
- The program ran in a temporary state directory (`WATCHDOG_*` overrides, real conf of this host): `probes` printed nothing (all five pass, `seen.*` markers for all), `tick` took 3 s, state `stage=ok failures=0`, heartbeat written, no evidence captured.
- Bug found and fixed on the way: a missing or incomplete `policy.json` made the program judge with empty limits; it now refuses (exit 2, nothing judged).

## Incident check

The incident of 2026-12-13 (kernel and launchd alive, `sshd-session`, bun and git silent, RustDesk and ssh unreachable): the `ssh` probe wants the `SSH-` banner, so an accept path that is wedged behind a completed handshake fails; `home` and `worktree` stat paths behind a dead mount fail. Any one failed probe fails the tick. Fixture case "the incident of 2026-12-13 with the real limits" (TypeScript, sh, Python oracle, PowerShell): ticks every 30 s from the first failure give `evidence` at 300 s, `detach` at 330 s and `reboot` at 510 s (8.5 min, inside the 10 min target); the boot (uptime below 600 s) is not counted. The test `the incident of 2026-12-13` replays the probes themselves: a silent listener plus a vanished home and worktree fail `home ssh worktree`.

Remote-desktop probe: decided against. RustDesk has no stable local listener (its direct port is opt-in, the default path is an outbound relay), so a "listener accepts" probe would never succeed once, stay disarmed by the marker rule and give a false sense of coverage. A WindowServer-only wedge that leaves sshd and the filesystem alive is therefore not caught; the `exec` probe and the banner of the mesh sshd cover the userland wedge seen so far.

## Test runs

Run serially with `SEMIO_TOOL_PYTHON=/usr/bin/python3` (Python 3.9, the oracle is 3.9 compatible; the pinned uv Python is not provisioned here). Discarded: runs that ended 75 (live tree not loadable or snapshot not sealable), 78 (stale snapshot) or on an invalid route table, all caused by edits of other agents in flight.

| File | Run id | Result |
|---|---|---|
| `🐕️watchdog/🧪️tests/🟦️.ts` (decision law incl. the incident case, TypeScript, sh, Python oracle, probes, ssh banner, incident replay, plist) | `20261215T192601075Z-54635-iawyd5` | 10 pass (PowerShell decision skipped: no pwsh) |
| `🥾️provision/🧪️tests/🟦️extraction.ts` | `20261215T204641606Z-32215-2lmte7` | pass |
| `🧪️tests/🩻️host-posture/🟦️.ts` | `20261215T204420294Z-26195-vbr0q5` | pass |
| `🛡️resilience/🧪️tests/🟦️.ts` | `20261215T204443885Z-26859-nn9evu` | pass |
| `🗺️topology/🧪️tests/🟦️.ts` (incl. new preflight `watchdog` and `--watchdog-only` tests) | `20261215T204546106Z-28094-8pzmob` | all pass except `the preflight catalogue ...`: `preflightTextV1("en","preflight.nope")` no longer throws (shared message renderer changed by someone else, not this work; every key incl. the new ones passes the en/de variable check before it) |
| `🥾️provision/🧪️tests/🟦️.ts` | `20261215T204611529Z-29571-6l2x6n` | all pass except `the companions of the real module ... no module imports them`: `🔁️replica/🟦️.ts` and `🧷️sidecars/🕸️mesh/🧩️gate-closure` now import `🥾️entry/🟨️.mjs` (not this work) |
| `🗺️topology/🧪️tests/🔵️.ts` (Windows harness) | not runnable | needs PowerShell 7, none on this host: the Windows provisioning (`-WatchdogOnly`, `-Plan`, step 8c) is reviewed, not executed |

Found and fixed by these runs: the extraction and shell-block tests broke on the moved helpers and an unbound `WATCHDOG_ONLY` (now `${WATCHDOG_ONLY:-0}`), an empty heartbeat counted as stale instead of missing, and the preflight counts (25 to 26 checks).

