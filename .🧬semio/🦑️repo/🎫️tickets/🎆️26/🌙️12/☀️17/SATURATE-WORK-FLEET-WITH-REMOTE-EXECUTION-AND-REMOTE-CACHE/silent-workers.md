# Eight silent macOS workers (2026-12-17, written 02:00 CET 2026-12-18)

## Top line

- 7 of 8 are back without any code change (m08 01:41, m10 01:42, m11 01:43, m18 01:53, m20 01:54, m13 01:56 CET; m17 daemon since 01:48, still applying a backlog, attest not yet fresh). **g1-m14 is still silent: it needs a person** (steps below).
- The machines did not crash into silence. Every one of them was **restarted (cold boot) between 20:54 and 21:30 CET and then sat at the login window**. All fleet services are per-user LaunchAgents of the graphical session, so with nobody logged in nothing runs: no daemon, no mesh sshd (22977), no attest. Ping and the refused ports are exactly what a Mac at the login window shows (port 22 is closed on healthy workers too, it is not the mesh port).
- **Why they restarted is not provable from the store and is not caused by our code** (evidence below). **Why a restart costs the machine for hours is our fault**: auto-login is documented but never set or checked. Fixed in provisioning, tested; it needs one operator action per Mac (cannot be done remotely).

## Evidence

1. Boot times from the gate `status` verb (`uptimeSeconds` against `wallMs`), compared with the last record of each machine:

| machine | last attest | booted | daemon started again |
|---|---|---|---|
| m08 | 20:52 | 20:54 (also 20:35, per the readiness report) | 01:41 |
| m11 | 21:06 | 21:16 | 01:43 |
| m13 | 21:07 | 21:22 | 01:56 |
| m17 | 21:00 | 21:27 | 01:48 |
| m18 | 21:20 | 21:28 | 01:53 |
| m20 | 20:38 | 21:29 | 01:54 |
| m10 | 20:32 | 21:30 | 01:42 |
| m14 | 21:13 | unknown (mesh refused) | not yet |

   The healthy m03, m07, m15, m16 booted on Dec 16 (uptime 26 to 49 h): no fleet-wide reboot happened.
2. Before the end every machine was healthy to the last second (gate `healthy`, roles running, no `service-failure`, `sidecar-crashes`, `replica-errors` entry in the window; the only `supervisor-restart.json` files are heal orders written at 23:12 to 00:47 for machines that were already down, and they were refused as "not a closed order" once the boot stage came back). Cut-off is abrupt and mid-write: a hard restart, not a service fault.
3. No fleet verb restarts a Mac. `restart-replica` is `launchctl kickstart -k` of the replica job; the only `shutdown -r` / `reboot -q` in the framework is the liveness watchdog (`🗺️topology/🐕️watchdog/🐚️.sh`). The Dec 16 macOS audit found it is not installed by any provisioning step, so it cannot be the cause (cannot be checked remotely: its log is under `/Library/Logs/semio-watchdog` on each machine). adopt and restart-replica also hit m07, m12, m16, m03, m15 which stayed up, and not m08, m10, m11, m13 which went down.
4. Fleet power did nothing: no `fleet.attempt`, heartbeats of the silent machines stop with the rest, `restart` is `false` on every heartbeat (macOS `pmset autorestart` never verified, provisioning not run or not root).
5. The Shelly strips (read only `Switch.GetStatus`, no auth) show the relay history in `v1/fleet/power/g1-m15.jsonl`: relays switched OFF and ON between 20:50 and 21:32 (20:51, 20:54, 21:14 to 21:16, 21:21 three outlets in the same second, 21:22, 21:28, 21:29, 21:32) with source `short_push` / `long_push`, which is the physical button of the strip. ON edges match the boot times (m11 boot 21:16:36 vs relay ON 21:16:35). So the restarts were most likely cold power cycles by a person at the rack. The outlet to machine mapping is not provable (`inventory.json` names outlets 01 to 16, not origins; the calibration is advisory), so I do not claim which button was which machine. A macOS update or a panic cannot be excluded for the very first death of m10 (silent from 20:32) but nothing in the store points to either.
6. Wake on LAN was tried once on m10 (magic packet to its MAC, 00:10 CET): no effect, and none was needed: the machines were awake at the login window. The fleet has no wake facility and, for this failure, none can help.

## Durable fix evaluated

- LaunchDaemon with `UserName`: the provisioning script (line 412 of `🥾️provision/🐚️.sh`) deliberately removed system daemons because only a session can show the "Files and Folders" consent for `~/Documents`. A signed host with Full Disk Access (provisioning `ensure_identity`) could run without a session, but installing a LaunchDaemon needs root and a rewrite of mesh, replica, relay and the `kickstart`/`bootstrap gui/<uid>` code paths, with no way to test it on a live fleet. Not possible without a person present and too risky to do blind; not done.
- Auto-login: the cleanest option. After any restart (power cut, update, watchdog, hand) the account logs in by itself and every LaunchAgent starts. Needs FileVault off (otherwise the unlock screen blocks, nothing can fix that unattended).

## Code change

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh`: new step `ensure_autologin` (macOS, called in step 4c after `ensure_power`). Reads `com.apple.loginwindow autoLoginUser`; ok when it names the worker account; with FileVault on it warns (en/de) that the machine stays silent after a restart; on a terminal it runs `sysadminctl -autologin set -userName <user> -password -` (prompts for the password); without a terminal it prints the exact command.
- Test `🗺️topology/🧪️tests/🟦️.ts` ("the macOS provisioning makes the worker account log in by itself ..."): five cases (already set, Linux no-op, FileVault on, other user and no terminal, terminal runs the command). Passes. Eight other tests in that file fail from another agent's in-flight preflight work (service, preflight catalogue); not touched.

## Operator steps (once per Mac, needs someone at the machine or a remote desktop; RustDesk runs on m18 and m20)

For every worker (m08, m10, m11, m13, m14, m17, m18, m20 first, then all others):
1. System Settings, Privacy & Security, FileVault: must be Off.
2. System Settings, Users & Groups, "Automatically log in as": `ueli`, enter the password. Or in a terminal on the Mac: `sudo sysadminctl -autologin set -userName ueli -password -`.
3. Check: `defaults read /Library/Preferences/com.apple.loginwindow autoLoginUser` prints `ueli`.
4. Also run the provisioning script once as root, or `sudo pmset -a autorestart 1 sleep 0 disksleep 0` (heartbeat shows `restart:false` everywhere), so a power cut restarts the Mac by itself.

**g1-m14 now**: it answers ping and mDNS, mesh refused, last attest 21:13. Log in `ueli` at the machine (screen, keyboard or RustDesk). If a dialog `"repo" would like to access files in your Documents folder` appears, press Allow. Then from g1-server: `repo fleet mesh call g1-m14 status`, `repo fleet why-not-ready g1-m14`.

## Per-machine state at 02:00

m08, m10, m11, m13, m18, m20: daemon running (native), attest fresh, readiness faults are their own lease/storage family (see m08-m12-m16-m17-readiness.md). m17: daemon running, applying backlog, attest stale until it catches up. m14: silent, operator login needed. Healthy: m02, m03, m07, m15, m16.
