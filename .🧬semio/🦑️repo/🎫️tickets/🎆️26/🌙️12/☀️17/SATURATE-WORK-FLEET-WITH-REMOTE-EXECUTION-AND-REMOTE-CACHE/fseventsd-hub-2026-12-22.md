# fseventsd on the hub (g1-server), 2026-12-22 about 23:00

## Measured
- pid 52611, up 2 days 6 h, 970 CPU minutes. Resident memory 3.8 to 5.5 GB (swings between samples), CPU 83 to 134 %.
- Events on the logged Data volume over 90 s: about 270/s. `~/.cache/semio` (content store) 90/s, `/private/var/folders` (test temp) 78/s, `/private/tmp/claude-501` 32/s, `/Users/Shared/semio-store` 29/s, checkout `.cache` about 30/s. On 2026-12-09 the hub ran at 2,000/s routed with fseventsd flat at 4 MB, so today's rate alone does not explain the size.
- Unprivileged `log show` had no overflow or "dropped event" lines, only client registrations. `lsof` and `sample` of fseventsd need root, so its internal state is not determined.

## Contributors found and removed
- 41 `git fsmonitor--daemon` processes, 40 of them serving throwaway test repositories below `$TMPDIR` (`replica-git-*`, `replica-gate-*`, `adopt-*`, `chaos-*`), 1 to 3 h old. Each holds its own FSEvents stream. All 40 ended; the daemon of the checkout was kept.
- 14 attached disk images whose backing files were already deleted (empty, no holder). Detached.
- Effect: resident memory fell to 3.8 GB once and was back at 5.5 GB a minute later. **This did not shrink fseventsd.** It keeps its heap until it restarts.

## Why the test daemons pile up (open, fix staged for after the freeze)
The replica's config normaliser sets `core.fsmonitor=true` in every worktree it manages, test repositories included, and tests do not stop the daemon at teardown. The 60 s reaper (`🌿️git/🧯️daemons`) leaves a repository with exactly one serving daemon alone, and never touches a daemon whose repository it cannot attribute. Fix: do not set `core.fsmonitor=true` for a worktree below the OS temporary directory, and reap daemons of temporary or vanished repositories.

## What a person with admin rights has to do
1. Restart the daemon: `sudo killall fseventsd` (launchd starts it again). The Rust replica daemon notices the dead stream through its canary probe and subscribes again; the checkout's git monitor restarts on the next `git status`.
2. Optional, so the warden can do this alone: a sudoers rule for exactly that command (`sudo visudo -f /etc/sudoers.d/semio-fseventsd`, line `ueli ALL=(root) NOPASSWD: /usr/bin/killall fseventsd`).
3. Optional, less Spotlight work: System Settings, Spotlight, Search Privacy: add `~/Documents/semio`, `~/.cache/semio`, `/Users/Shared/semio-store`.
