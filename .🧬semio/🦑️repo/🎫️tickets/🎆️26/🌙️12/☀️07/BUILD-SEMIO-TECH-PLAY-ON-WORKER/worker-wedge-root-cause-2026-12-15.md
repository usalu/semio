# Worker Wedges: Root Cause and Why the Goal Stalled

## Outages

| # | Userland stopped | Power cycle | Running work | Disk-image signal right before the stall |
|---|---|---|---|---|
| 1 | 2026-12-13 15:55:55 | 16:26 | Play release, graph planning | About 1,640 `hdiutil`/`diskutil` spawns in 7 s against the `.cache/b/*/fixed.dmg` stores |
| 2 | 2026-12-13 16:41:32 | 16:43 | Fix agents running `repo test-file` (no build) | `hdiutil`/`diskutil` spawned at 120–317 per minute |
| 3 | 2026-12-14 10:03:37 | 2026-12-15 05:21 | Resumed fix agents running `repo test-file` | `~/.lv.asif` attached after the unclean shutdown at 10:00:37. `diskimagesiod` then dirtied 2.1 GB in 47 s. Disk19 (the image's APFS) logged its last flush at 10:01:59 |

The signature is the same each time. Bun, git and `sshd-session` stop within seconds, and new SSH and RustDesk connections are never served. The kernel, loginwindow and the main volume's APFS keep logging. Incident 3 kept logging for 19 h. No panic, watchdog, thermal or jetsam event occurred, and memory was moderate (6.6–7.8 GB available in incident 1). NFS was clean: it logged no "not responding" event, and the server answers in under 1 ms. Disk space was not a factor.

## Root Cause

The repo's hot I/O runs through userspace-served block devices: macOS disk images handled by `diskimagesiod`. They include the fixed DMG stores under `.cache/b/*` and the ASIF overlay `~/.lv.asif` that holds every source-snapshot lane. Under bursty writes, `diskimagesiod` stalls; it already logs daily "disk writes" resource reports of 2–8.6 GB. Every process that touches those mounts then blocks uninterruptibly. That includes any tool that lists or stats mounts. Probe loops that re-spawn `hdiutil`/`diskutil` without killing the stuck child pile up. Nothing on the host detects or recovers the wedge, so it lasts until a human cuts power.

The confidence is high on the class (userspace disk-image I/O wedge) and medium on the exact trigger inside `diskimagesiod`. No spindump exists, because no evidence capture was in place.

Aggravating design facts:
- Snapshot lanes live on a different filesystem than the worktree. Every capture therefore copies about 2 GB physically instead of using `clonefile(2)`, which is instant and copy-on-write on the same APFS volume.
- A ticket LaunchAgent with `RunAtLoad=true` restarted heavy work right after the unclean boot. It is now disabled.
- The capacity gate over-granted memory. The fix is in source (`settleGraphPlanDecisionV1`, TS and Rust) and is not yet tested.

## Why the Goal Stalled

1. The coordinating session and all its agents ran on the same host. When the host wedged, every planner and worker died with it, and nothing outside the host noticed.
2. The host had no self-recovery: no liveness watchdog, no evidence capture and no reboot policy. Each wedge cost 17–19 h until a human intervened.
3. The resumed verification runs (`repo test-file`) used the same disk-image path that wedges. Verifying the fixes re-triggered the fault.
4. The progress of the fix agents existed only in their transcripts until they wrote their notes, so each restart lost work.

## Long-Term Fixes (In Progress)

1. **Kernel-native storage only.** Remove DMG and ASIF images from the build path: plain directories on the worktree volume with an in-process disk budget, plus `clonefile`, reflink or block-clone snapshots. This also makes each snapshot capture instant. Design: `storage-without-disk-images-design.md`.
2. **Root liveness watchdog in fleet provisioning** (macOS LaunchDaemon, systemd and a Windows service, driven by one schema policy). It runs bounded probes (exec, stat, fsync, sshd accept). On sustained failure it captures evidence, then force-detaches images, then reboots with a rate limit. Provisioning also sets `pmset autorestart 1`. The work is in `worker-liveness-watchdog.md`. Applying it needs one `sudo` provisioning run per worker.
3. **No subprocess probes on hot paths.** Mount and memory facts are read in process. Any remaining disk tool runs through one cross-process runner that kills the child on timeout.
4. **Memory gate** never grants beyond measured availability. An unfundable growth request ends in a bounded denial instead of waiting forever.
5. **Agent durability.** Every agent writes its state into the ticket as it goes, not only at the end. Until fixes 1 and 2 land, heavy verification on this host avoids the image-backed snapshot path.
