# Prompts for Machines Not in the Mesh (2026-12-16)

Paste each prompt into a Claude Code session opened on that machine, inside its semio worktree: `~/Documents/semio` (macOS), `~/semio` (Linux), `C:\semio` (Windows). Every prompt is self-contained. They share one goal: the machine runs the fleet SSH mesh (sidecar `fleet-mesh`, a user-level sshd on port 22977 with the fleet gate) and reaches every peer. The details of each situation are in `ssh-reach-2026-12-15.md` and the other notes of this ticket folder.

All prompts can be checked from g1-server: `repo fleet mesh probe` and `repo fleet mesh call <origin> status`.

---

## g1-m02, g1-m07, g1-m10, g1-m16, g1-m18 (macOS, moved off the old native binary 5b809c)

Replace `<ORIGIN>` with `g1-m02`, `g1-m07`, `g1-m10`, `g1-m16` or `g1-m18`.

```text
This machine is fleet origin <ORIGIN> of group g1 (group server g1-server, 192.168.178.70, store mounted at /Volumes/semio-store). Goal: this machine runs the fleet SSH mesh (sidecar fleet-mesh, a user-level sshd on port 22977) and reaches every peer, with no further manual step.

Known state, as seen from the store:
- The replica daemon runs current native code but was moved tonight from the old native binary 5b809c.
- It applied its whole backlog and reports converged.
- Its worktree still holds stale copies of files the fleet changed later. For example 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs should have sha256 f05ff6d2… or newer.
- Its fleet-mesh sidecar therefore runs old mesh code: its roster entry is unsigned and it admits no peer (accepted 0, known 0).

Steps:
1. Check the drift. `cd 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica && repo ./📜️script.ts verify --json` lists the files that differ from the store, and `shasum -a 256` on the healer file above shows the stale copy.
2. Bring the tree to the fleet's heads receive-only, as described in the README of the shared-worktree module, section "Existing repository and relocate". Use the rebaseline of the replica (`.cache/f/boot/rebaseline.json` through `repo ./📜️script.ts ...`), or re-run the provision script `🗺️topology/🥾️provision/🐚️.sh g1 <ORIGIN> --user $(whoami)`, which needs sudo once. Local changes go to `.cache/f/lost/`; keep them.
3. Make sure the installed `repo` binary is current: `repo run repo-mcp:install`. Then restart the replica service: `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`.
4. Verify:
   - `launchctl print gui/$(id -u)/tech.semio.fleet.mesh` shows `state = running`;
   - `nc -z 127.0.0.1 22977` succeeds;
   - `<store>/v1/fleet/mesh/roster/<ORIGIN>.json` carries a `signature`;
   - `<store>/v1/origins/<ORIGIN>/mesh.json` shows `accepted` above 0 and probes `ok`;
   - `repo fleet mesh probe` reaches g1-server, g1-m08 and g1-m13.
5. If anything fails, read `~/Library/Application Support/semio/fleet/mesh/service.log` and `sshd.log`, and `.cache/f/sidecars/fleet-mesh.log`. Fix the cause in the repo code, not just locally, and follow CLAUDE.md (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING).
```

## g1-m04 (Linux `ueli-workstation-lin-1`, 192.168.178.76)

```text
This machine is fleet origin g1-m04 (Linux) of group g1 (group server g1-server, 192.168.178.70). Goal: the fleet SSH mesh runs here (a user-level sshd on 22977) and every peer reaches it.

Known state:
- Its fleet-mesh sidecar runs and reaches every peer outbound.
- Its own sshd never starts, because `systemctl --user` fails under the system unit of the replica: "$DBUS_SESSION_BUS_ADDRESS and $XDG_RUNTIME_DIR not defined". The current code fixes this (meshUserBusEnvironmentV1, enable-linger, a detached serve fallback), but this machine has not adopted it yet.

Steps:
1. `loginctl enable-linger $(whoami)`, then check that `/run/user/$(id -u)/bus` exists.
2. Make sure the openssh server binary exists (`command -v sshd` or `/usr/sbin/sshd`); otherwise install the distro package (openssh), but keep the system sshd service disabled.
3. Update the replica to current code: `repo run repo-mcp:install`, then restart the replica unit with `sudo systemctl restart semio-fleet-replica`, or re-run `🗺️topology/🥾️provision/🐚️.sh g1 g1-m04 --user $(whoami)`.
4. Verify:
   - `systemctl --user status semio-fleet-mesh.service` is active;
   - `ss -ltn | grep 22977` shows the listener;
   - `<store>/v1/origins/g1-m04/mesh.json` shows `service: running`;
   - `repo fleet mesh probe` works.
5. If it fails, read `~/.local/share/semio/fleet/mesh/service.log` and `sshd.log`, and fix the cause in the repo code (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING, CLAUDE.md).
```

## g1-m11 (macOS `ueli-workstation-mac-mini-m4-16gb-256gb-08-lan`, 192.168.178.93)

```text
This machine is fleet origin g1-m11 of group g1 (group server g1-server, 192.168.178.70). Goal: the fleet SSH mesh runs here (a user-level sshd on 22977) and every peer reaches it.

Known state:
- The replica daemon (code 9f45a6f9) is wedged: about 105 million `blocked:publish-lag` notes, its file event source dead since 2026-12-13, and a hybrid clock about 2,900 min stale.
- Its worktree is half-applied, so its pending code fails the self-check (`reflogEntriesV1` missing).
- Its old reader rejects events with the new `base` field.
- It is retired (stale-base-write), so it must not publish its stale tree.

Steps:
1. Stop the wedged daemon: `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`. If the boot stage comes back on the same code, re-run `🗺️topology/🥾️provision/🐚️.sh g1 g1-m11 --user $(whoami)` (needs sudo once). The boot loop then falls back to the store's current code; that is how g1-m04 recovered.
2. Then bring the tree to the fleet heads receive-only (the rebaseline of the replica; the README of the shared-worktree module, section "Existing repository and relocate"). Local differences go to `.cache/f/lost/`; keep them.
3. `repo run repo-mcp:install`.
4. Verify:
   - `launchctl print gui/$(id -u)/tech.semio.fleet.mesh` is running;
   - `nc -z 127.0.0.1 22977` succeeds;
   - `<store>/v1/fleet/mesh/roster/g1-m11.json` is signed;
   - `repo fleet mesh probe` works.
5. If it fails, read the mesh `service.log` and `sshd.log` and `.cache/f/sidecars/fleet-mesh.log`, and fix the cause in the repo code (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING, CLAUDE.md).
```

## g1-m06 (macOS `ueli-workstation-mac-mini-m4-16gb-256gb-04-wlan`, 192.168.178.86)

Log in on the machine first (or reboot it with auto-login enabled). It answers ping, but no service runs and no user session exists. Then paste:

```text
This machine is fleet origin g1-m06 of group g1 (group server g1-server, 192.168.178.70). Goal: the fleet SSH mesh runs here (a user-level sshd on 22977), every peer reaches it, and it comes back by itself after every reboot.

Known state:
- The replica daemon stopped on 2026-12-15 around 07:00, and nothing ran afterwards.
- Its mesh service likely died from the launchd bug that is fixed in current code: bootout and bootstrap without a kickstart.
- An `adopt-store` order from heal-g1-m03 waits in `<store>/v1/origins/g1-m06/supervisor-restart.json` and runs on the next boot stage start.

Steps:
1. Check that automatic login is enabled for this account (System Settings > Users & Groups), so the per-user LaunchAgents start after a reboot. If FileVault blocks auto-login, tell the user.
2. `launchctl print gui/$(id -u)/tech.semio.fleet.replica` and `.../tech.semio.fleet.mesh`. Kickstart both if they are loaded but not running: `launchctl kickstart -k gui/$(id -u)/<label>`.
3. Wait for the replica to apply the pending order and catch up (`<store>/v1/origins/g1-m06/attest.json` fresh). Then `repo run repo-mcp:install`.
4. Verify:
   - `nc -z 127.0.0.1 22977` succeeds;
   - `<store>/v1/fleet/mesh/roster/g1-m06.json` is signed and fresh;
   - `repo fleet mesh probe` works.
5. If it fails, read the mesh `service.log` and `sshd.log`, and fix the cause in the repo code (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING, CLAUDE.md).
```

## g1-m05 (Windows `desktop-6nsleuo`, 192.168.178.65)

```text
This machine is fleet origin g1-m05 (Windows) of group g1 (group server g1-server, 192.168.178.70). Goal: the fleet SSH mesh runs here (a user-level sshd on port 22977, no admin needed) and every peer reaches it.

Known state:
- The machine is on, but its replica daemon has not attested since 2026-12-14 01:59.
- No sshd was ever found: the mesh reported `mesh.sshd-missing`.
- Current code provisions a pinned user-level Win32-OpenSSH 10.4p1 as repo tool `openssh`.

Steps (PowerShell):
1. `schtasks /Query /TN semio-fleet-replica /V /FO LIST` and the replica logs: find why the daemon stopped. Restart it with `schtasks /End /TN semio-fleet-replica` then `schtasks /Run /TN semio-fleet-replica`, or re-run `🗺️topology\🥾️provision\🔵️.ps1` for group g1, origin g1-m05.
2. Once the daemon runs current code: `repo run repo-mcp:install` and `repo tools setup openssh`.
3. Check that the logon task `semio-fleet-mesh` exists and runs.
4. Allow inbound TCP 22977 for the current user's sshd in Windows Defender Firewall, private profile. If that needs admin, ask the user to confirm the rule.
5. Verify:
   - `Test-NetConnection 127.0.0.1 -Port 22977`;
   - `<store>\v1\fleet\mesh\roster\g1-m05.json` is signed and fresh;
   - `repo fleet mesh probe` works.
6. If it fails, read `%LOCALAPPDATA%\semio\fleet\mesh\service.log` and `sshd.log`, and fix the cause in the repo code (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING, CLAUDE.md). This is the first real Windows run of the user-level sshd.
```

## g1-m15 (macOS `uelis-mini-6`, 192.168.178.195)

It was in the mesh until about 00:45 and has been silent since. Use this prompt only if it does not recover by itself:

```text
This machine is fleet origin g1-m15 of group g1 (group server g1-server, 192.168.178.70). It was part of the fleet SSH mesh until about 2026-12-16 00:45, then stopped answering on port 22977, and its attest went stale.

Find out why the session or the daemons froze:
- `uptime` and `vm_stat` for memory pressure;
- `ps -axo pid,etime,%cpu,rss,comm -r | head -30` for runaway or zombie processes; end leaked repo processes with `repo fleet collect g1-m15 --what=leaked-processes`;
- disk space with `df -h`; if it is low, `repo fleet collect g1-m15`.

Then kickstart `gui/$(id -u)/tech.semio.fleet.replica` and `tech.semio.fleet.mesh` if they are not running.

Verify that `nc -z 127.0.0.1 22977` succeeds and that `repo fleet mesh probe` reaches g1-server. If one cause keeps freezing machines (m01 and m03 froze the same way on 12-15), fix it in the repo code (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING, CLAUDE.md).
```

## g1-m19 (macOS `uelis-mac-mini`, last seen at 192.168.178.189 / .146, offline 7 days)

Power it on and log in, then use the g1-m02 … g1-m18 prompt above with `<ORIGIN>` = `g1-m19`. Add this first step: check `<store>/v1/origins/g1-m19/supervisor-restart.json`. A `rebaseline` order waits there, and the tree is 7 days old, so it must rejoin receive-only and must not publish.

## g1-m09 (never enrolled)

```text
This machine is to become fleet origin g1-m09 of group g1 (group server g1-server, 192.168.178.70, NFS export /Users/Shared/semio-store). Goal: it joins the shared worktree and runs the fleet SSH mesh (a user-level sshd on 22977) like every other worker, with no manual step after this one.

Steps:
1. Follow the README of 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, section "Run day 0 first" and the provision section: `sudo bash 🗺️topology/🥾️provision/🐚️.sh g1 g1-m09 --user $(whoami)` on macOS or Linux, or `🔵️.ps1` on Windows. If no checkout exists yet, take the bootstrap archive from the store.
2. Enable auto-login on macOS, so the per-user LaunchAgents survive reboots.
3. Verify:
   - `<store>/v1/origins/g1-m09/attest.json` is fresh;
   - `<store>/v1/fleet/mesh/roster/g1-m09.json` is signed;
   - `nc -z 127.0.0.1 22977` succeeds;
   - `repo fleet mesh probe` works.
4. Fix any cause in the repo code (ticket 26/12/10/FLEET-SSH-MESH-AND-SELF-HEALING, CLAUDE.md).
```

## Groups g3 and g4 (`semio-01-p1-g3-*`, `semio-01-p4-g4-*`)

They are not enrolled in any store g1 can see, and no group server or relay exists for them (the topology names g2 to g5 Linux servers that do not exist). They first need their group servers provisioned (`🗺️topology server-plan --group g3|g4`). Then every member gets the g1-m09 prompt with its own group and origin.
