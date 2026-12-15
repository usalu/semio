# Worker freeze 2026-12-13 (Mac mini, boot 16:26:26 PST)

Scope: read-only forensics of the unified log 15:40-16:32 (`prehang.log`), RustDesk logs, build and run logs. Times are PST.

## Verdict

- Not a memory-exhaustion crash. No jetsam kill of a non-idle process, no low-swap or no-space message, no thrash stall.
- Not a kernel watchdog panic. No panic report; the next boot logs `*UNEXPECTED SHUTDOWN DETECTED*` (16:26:40.520) and `No previous DumpPanic finish cookie` (16:26:40.516).
- Two separate events:
  1. **15:55:55: the whole semio userland wedged**, while the OS stayed healthy.
  2. **~16:20-16:22: the machine went dark** (last log entry 16:21:42.963). The cause is not in the logs.
- The build's memory pressure is a plausible trigger for event 1 (capacity gate and queued grant). It is not proven for event 2.

Confidence: high that memory or disk exhaustion did not directly crash the OS (about 85%). Low (about 30%) on the cause of the final dark period.

## 1. Memory timeline

Only source: the kernel `memorystatus` idle-exit lines (page size 16 KiB).

| Time | Event |
| --- | --- |
| 15:47:48.654 | `DockHelper [65354] exceeded mem limit: ActiveSoft 15 MB (non-fatal)` |
| 15:52:27-52:52 | 26 idle-exit kills, 1 per second (amsengagementd, photoanalysisd, cloudd, CommCenter, ...). First line: `avail=434166 pages (6.6 GB) compressor_size 6.5 GB`. After the kills: avail 7.8 GB, compressor 5.3 GB |
| 15:54:30-54:33 | 5 more idle-exit kills at avail 6.7 GB, compressor 6.5 GB |
| 15:55:12-55:13 | Last 2 kills: `SetStoreUpdateService`, `MTLAssetUpgraderD`. avail 436874-456925 pages (6.7-7.0 GB), compressor 6.2-6.5 GB |
| 15:55:13 to 16:21:42 | No further memorystatus lines |

- The compressor held 5-6.5 GB on a 16 GiB machine, yet available memory stayed at 6.6-7.8 GB. That is idle-exit pressure (`rf:low` / `rf:high`), not critical.
- No `vm_reclaim` error was fatal. Failed `free(reusable)` appears at 15:50-15:57 only as err=1 noise.
- `LowMemoryPanel doLowMemorySampleSequence | Enter` fires every 2 s from 15:40:01 to 16:21:42.962 (30 per minute, 1252 lines). It is a sampler. There is no presentation line, so the panel never showed.
- Heartbeat regularity: the largest gap between loginwindow samples is 2.3 s over 15:40-16:21:42. The largest gap between kernel `Unified Timer` ticks (2 s) is 2.009 s until 16:19:58.655. A thrashing system would show multi-second gaps.
- Largest processes cannot be named from the unified log. Only the build log gives a figure: slice worker 3977 MB against a 3413 MB reservation.
- Spotlight storm: `mds_stores` logged 37,064 query lines at 15:55:22-55:55. Spotlight was also killing `mdworker_shared` with SIGKILL (ran 42 s to 103 s) from 15:45 to 15:56.

## 2. Disk

- `df` now: 41 GiB free of 228 GiB (Data volume 80% used).
- `lowDiskSpace:0` in every `mds` policy line. There are no `ENOSPC` or no-space messages.
- No swapfile creation pre-boot. The only `swapfile creation thread` lines are post-boot (16:26:31), and `/System/Volumes/VM/swapfile0` is 1 GiB.
- Disk was not a factor.

## 3. Hang or panic, and who stopped when

Sequence of last signs of life:

- 15:55:47 `hdiutil` / `diskutil` last logs. 1640 pids spawned in 7 s (69288 to 70928: `hdiutil`, `mount`, `launchctl`, `ls`, `sshd-session`).
- 15:55:51.333 last kernel `tcp accept` on the SSH port 22977. Last `sshd-session` at 15:55:51.897.
- 15:55:54-55 build log ends. Last `launchctl print` at 15:55:54.937. Last `.cache` file write at 15:55:55.
- After that, 42 more inbound SSH connections (15:56:09 to 16:19:40) completed the TCP handshake at kernel level but were never accepted and no `sshd-session` started. The SSH listener was wedged.
- RustDesk: connection manager closed at 15:48:04.771 (`cm ipc connection closed`). The server log's last line is 15:54:58 (heartbeat to hbbs `192.168.178.32:21114` timed out, x39). That API was already timing out at 15:44 and 15:48, so it predates the build (started 15:49:22) and is unrelated. Last RustDesk probe exec: 15:55:40.9 (ASP provenance line).
- Supervisor `python3.14` (pid 65721) is still reported by powerd at 16:14:04 (`Semio Play release supervisor`, age 24:40). No launchd exit for `tech.semio.worker.play-release` (pid 65710) or `.command` (65726). The processes were alive but not progressing.
- launchd, kernel timer, loginwindow, dasd, watchdogd (`AppleLOM.Watchdog` lookup every 20-40 s) and the `tech.semio.fleet.store-mount` job (every 60 s, exit 0 in about 25 ms) ran normally through 16:19:59. fork, exec and file reads worked.
- Kernel, launchd and watchdogd lines stop at 16:19:58-59. The last userspace entries are `dasd` 16:21:26 and `loginwindow` 16:21:42.963. Persisted log flush lag is unknown, so the real stop could be later, up to boot at 16:26.
- No `watchdogd` timeout, stackshot or `userspace watchdog` line. No panic file. No `.panic`, no `JetsamEvent`. The only diagnostic reports in the window are unrelated (`Claude Helper` disk-writes 15:49, post-boot ANECompilerService).
- `pmset -g log` has no sleep, wake or thermal event. The last assertion summary is 16:14:04.

Interpretation:

- The build tree plus the SSH listener went idle at 15:55:51-55 with the OS healthy, for about 25 minutes.
- The final stop shows no degradation (no gaps, no kills, no errors), so it looks like a sudden hard stop. That is consistent with a hardware/firmware-level hang or power loss, or an operator power-cycle before any watchdog fired. It does not fit memory starvation.

## 4. Build log (15:49:22 to 15:55:54)

- Run `20261213T234922167Z-65706-fw5t69`. Graph slice worker used 3977 MB against a 3413 MB reservation.
- The gate said `1421 MB available above the 3276 MB floor`, then 2 s later `host capacity granted 6420 MB`, while the host log shows `still running after 1320 s` at `source.served`.
- That pattern is a capacity-gate/accounting inconsistency, and a likely reason for the build wedge at 15:55:55. It cannot explain the later OS stop.

## Causal chain (most probable)

1. The build raises memory pressure from 15:52 (compressor 5-6.5 GB, idle-exit kills at 15:52, 15:54, 15:55). Spotlight and `hdiutil` / `diskutil` / `launchctl` churn add load.
2. About 15:55:55 the semio userland (repo/bun/supervisor) and the SSH accept path stop making progress. Cause unknown: a deadlock in the capacity gate/queue, or a stuck disk-image / mount operation. The mount helper `hdiutil` / `diskutil` activity burst right before is a candidate.
3. The OS then runs idle for 25 minutes until it stops at about 16:21:44 or later, with no trace. The operator hard power-cycle comes after.

## Missing evidence

- RSS per process at 15:55 (needs a `top` / `vmmap` snapshot or the Warden capacity samples; none were found under `.cache` in the window).
- The exact time of the RustDesk disconnect from the user's point of view.
- Flush lag of the persisted log tail.
- Any `diskimagesiod` / `hdiutil` stall evidence for 15:55 (no `diskimagesiod` entry in the window).
- A panic or hardware-event record (none exists; check the power supply, the SMC/firmware reset history and whether the user held the button before 16:26).
