> **FIRST, before any recovery (2026-12-22 14:40).** Before m01, m03, m04, m05, m06, m10, m12, m17, m21 or m22 is brought back, or has sync turned on, its reverted manifests must be saved, or marked "not readable", in `healer-reverts-to-restore-2026-12-22.md`. The reason: from 12-20 until 14:14 today the hub's old healer republished its own manifests over these machines' never-published versions, and those republish puts still wait in the journal. A machine that resumes syncing applies them immediately, because their base matches its content exactly, and the author's version is then only in `lost/`, or gone. Nobody, user or session, ends such an outage or turns sync on before that.
>
> Status: m01 is saved (8 current, 2 from lost/, 1 not recoverable). m08 is saved (2 current, 4 from lost/, 1 newer edit, 6 not recoverable).

> **lost/ and rebaseline (from the code, 14:50).**
>
> - Set-aside rounds under `.cache/f/lost` are kept for 30 days, and the newest 16 always stay (`replicaLost` in `🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json`). collect-disk prunes only expired rounds, so today's rounds are safe.
> - A healer orders `rebaseline` in two cases. Either a peer is reachable, its replica lives with a stale health record ("wedged"), it is not start-hung, and a `restart-wedged` ran at least 5 min earlier (cooldown 1 h). Or the peer keeps re-asserting older content (`healer/🟨️.mjs:120, :166`).
> - A machine waiting for consent (consent-pending or start-hung) is never rebaselined. That covers m08, m17, m10 and m22 while they wait.
> - Next candidate: **m12** (restart-wedged at 14:00 and again at 14:16). After their restarts, m06 and m16 can turn wedged and follow.
> - A rebaseline moves the machine's unpublished files into lost/, where they stay readable through the gate's `lost` verb for 30 days.

# Worker recovery, 2026-12-22 06:40–06:55 (read-only through the gate)

| Machine | Cause | Gate fix? | Action |
|---|---|---|---|
| g1-m16 | The new start (05:35–05:39) hangs in the macOS consent wait: "no sign of life within 90 s … launch agent blocks until Files and Folders consent", "the service shell cannot list the cache images folder (file access consent of the shell)". The old daemon pid 80232 still holds its beat in `retired-read` (frozen 2 h). Disk: 26.0 GB free, 24 GiB soft floor, 39 cleanup passes found nothing; 174 GiB unaccounted (unwalked sibling volume). | No: a restart lands in the same consent wait. | User at m16 (below). |
| g1-m01 | The gate's own read of `.cache/f/health.json` blocks 25 s, which is the consent-wait signature (a process without the Documents grant reading under ~/Documents). Replica pid 767 alive, NFS store mounted, uptime 29 h, 3 zombies. | No. A restart risks the same hang. Saving first is impossible while reads block. | User at m01 (below), then save, then restart. |
| g1-m06 | `/Volumes/semio-store` is not mounted. Boot: "Sharing the code of the worktree failed: Permission denied (os error 13)", "Sealing or publishing the code failed: os error 13" (04:41); the scan publishes 0. | No. Mounting needs root (LaunchDaemon `tech.semio.fleet.store-mount`). | User at m06 (below). |
| g1-m12 | The service runs `~/.local/share/semio/launcher/bin/repo boot.prev.mjs`. The Go launcher (`🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go:443`) refuses: "exact declared managed workspace generation path required". m12's `node_modules` link (89 bytes, set 12-21 20:41) does not point to a declared generation (the hub's is 76 bytes: `.cache/b/d/m/j/<20 hex>/node_modules`). Its remedy, `repo dependencies sync --all`, needs the same launcher, so it is a deadlock. Earlier: boot 57 exit 75, "Sharing the code of the worktree failed: File exists (os error 17)", plus "refused-same-version: boot.mjs differs from the installed program of version 57". | No verb repairs node_modules. | Launcher fix (classify a foreign target as detached or drifted, so the repair can run), or the user at m12 (below). Waiting on the sibling's os-17 findings. |
| g1-m10 | Consent hang plus the maxLength loop; the user was asked. | Watch only. | — |

## Shortest steps at the machines

**m16 and m01: allow the pending file-access prompt.**
1. Unlock the Mac.
2. If a dialog "… would like to access files in your Documents folder" (or "on a network volume") is open, click **Allow**.
3. Otherwise open **System Settings → Privacy & Security → Files and Folders**. For each listed SemioFleetHost, sshd-keygen-wrapper or `repo` entry, switch on **Documents Folder** (and **Network Volumes**).
4. On m01, nothing else is needed: the replica (pid 767) is alive. Then the gate can save m01's unpublished files before any restart.

**m06: mount the store.**
1. In Terminal, run `sudo launchctl kickstart -k system/tech.semio.fleet.store-mount`.
2. Check with `mount | grep semio-store`; it should show `…:/Users/Shared/semio-store on /Volumes/semio-store (nfs …)`.
3. If it still isn't mounted, run `sudo launchctl print system/tech.semio.fleet.store-mount | tail -20` and send the output (the daemon holds the exact mount options).
4. The replica service then picks it up within a minute.

**m12: reset the stale dependency link** (only if the launcher fix doesn't come first).
1. In Terminal on m12, run `cd ~/Documents/semio && ls -l node_modules` and note the target.
2. Run `rm node_modules`. It is a link, so no data is removed.
3. Run `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`. The boot re-provisions dependencies.

## Update 06:55

- **m12, step verified:** with the launcher moved aside, boot.sh 57 (tested in a temporary HOME: launcher absent, `repo` on PATH a dangling link, cached bun present) falls through to the cached bun at once, and boot.mjs runs. boot.mjs does not reinstall the launcher. The user step for m12 is: move `~/.local/share/semio/launcher/bin/repo` aside.
- **Correction:** the launcher check is on live. g1-m12 put `🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go` at 12-22 02:31:49 and 02:32:00 (5d2857e3067e → 55e980678af6). Any launcher rebuilt from live carries it (g1-server-1245).
- **m16:** no verb ends the frozen daemon 80232.
  - `end-orphans` sees 0 orphans, `reap` only the zombies under ppid 50411, and `restart-replica` (run by the sibling at 06:40:15, 87953 → 21105) left it.
  - Its frozen beat and the new start's consent wait both point to the missing Documents grant. The user's Allow should free both; otherwise `kill 80232` at the machine.
- **m01:** untouched.

## Before clicking Allow on a returning machine (2026-12-22 11:50)

When the role comes back, it adopts an in-flight stage even when that stage is held. If the old stage process is still alive, the role lets it finish, including its install, within the first minute. The gate cannot check or end processes (it is read-only and has no process list), so this step is done at the machine, before the Files & Folders click:

| Machine | Stage marked running | Recorded stage pid | Record time |
|---|---|---|---|
| m17 | native | 40974 | 12-22 08:20 |
| m22 | native | 22587 | 12-22 08:33 |
| m21 | worker-status | 27666 | 12-22 08:53 |
| m05 | native | 5368 | 12-21 22:01 |

1. In Terminal on that machine: `ps -o pid,pgid,etime,command -p <pid>`.
2. If it is still a `repo`, `bun`, `cargo` or `boot` process of the stage, end it together with its group: `kill -TERM -<pgid>`. If it is gone, or the pid now belongs to something else (after a reboot), do nothing.
3. Then click Allow.

The code fix (end a held in-flight child once, with a typed reason) is the sibling's `next-install/held-proof/held-fix.diff`, planned for install B.
