# Disk Usage Audit 2026-12-16

Read-only audit of `/System/Volumes/Data` on macOS. Nothing was deleted, moved, modified or killed. Sizes are allocated sizes from `du -h` (`-x` where noted). `tmutil listlocalsnapshots /` reports no local snapshots.

## Volume state

- Now (about 05:25): 228 GiB total, 172 GiB used, 5.3 GiB available (98 % capacity).
- Reported drop: about 20 GiB free at 23:06 on Dec 15 to 3.8 GiB at about 05:10 on Dec 16.

## Top consumers

| # | Path | Allocated | Last modified | Live? | Grew since 23:00? | Safe to reclaim? |
|---|------|-----------|---------------|-------|-------------------|------------------|
| 1 | `~/Documents/semio/.cache/b/r/fixed.dmg` | 23 GiB (apparent 27 GB) | 05:18 | Attached r/w, held open by `diskimage` PID 72422 | Yes, still growing (22 G at 05:14, 23 G at 05:18) | No, in use |
| 2 | `~/.lv/o` (only child `3f08`: `s` 15 GiB, `c` 4.7 GiB) | 20 GiB | Dec 13 21:10 (`3f08`: Dec 13 08:38) | Not checked for handles | No (last write Dec 13) | No, unclear whether this is the live store, so do not touch |
| 3 | `~/.lv.asif` | 14 GiB | 05:22 | Attached r/w (`/Users/ueli/.lv.asif`, PID 6931) | Yes, modified at 05:22, born Dec 8 | No, in use. May overlap item 2, so do not add the two together |
| 4 | `~/Documents/semio/.cache/b/d/fixed.dmg` | 6.0 GiB (apparent 29 GB) | 05:15 | Attached, PID 73771 | Yes. Born Dec 16 01:23, growing | No, in use |
| 5 | `~/Documents/semio/.cache/b/t/fixed.dmg` | 2.3 GiB | 05:15 | Attached, PID 4793 | Yes, modified since 23:00 (born Dec 4) | No, in use |
| 6 | `/private/var/folders/nl/.../T` (user temp) | 5.1 GiB | Dec 12 to Dec 16 | Mixed | Yes | See items 7 and 8 |
| 7 | `.../T/semio-repo` (plans and seals JSON) | 3.4 GiB | Dec 16 00:06 to 00:37 | Repo tool temp output | Yes | Probably, after confirming no repo build is running |
| 8 | `.../T/semio-walk-image-*` (34 dirs, about 57 MiB each) | about 1.9 GiB total | Dec 12 to Dec 16 03:35 | Leftover walk temp dirs | Yes, most since 23:00 | Yes, once no walk is running |
| 9 | `~/Documents/semio/.cache/f` | 2.8 GiB | 05:18 (`daemon.lock`, `graph-state`) | Yes, replica daemon store | Yes (`state.ckp`, `state.ckp.prev` and `held-stale.jsonl` at 237 MB each) | No |
| 10 | `~/Documents/semio/.cache/b/p/fixed.dmg` | 630 MiB | 04:55 | Attached, PID 73202 | Yes, born Dec 16 01:23 | No, in use |
| 11 | `~/Library/Caches` (total) | 4.4 GiB | mixed | | | See below |
| 12 | `~/Library/Caches/com.anthropic.claudefordesktop.ShipIt` | 721 MiB | Dec 16 00:58 | Claude app update staging | Yes, extracted at 00:58 | Yes, once no Claude update is in progress |
| 13 | `~/Library/Caches/com.openai.codex` | 1.6 GiB | | Codex app cache | Unknown | Yes, regenerable |
| 14 | `~/Library/Caches/Google`, `Firefox`, `Homebrew`, `bun`, `go-build` | 425 MiB, 346 MiB, 150 MiB, 111 MiB, 110 MiB | | Tool and browser caches | Unknown | Yes, regenerable |
| 15 | `~/Library/Caches/semio-repo`, `~/Library/Caches/semio` | 308 MiB, 202 MiB | | Repo tool cache | | No, not checked for use |
| 16 | `~/Library/Logs` (total) | 494 MiB | | | | |
| 17 | `~/Library/Logs/semio-fleet-replica.log.2` | 398 MiB | | Rotated replica log | | Yes, after rotation is complete |
| 18 | `~/Library/Application Support/Google/GoogleUpdater/crx_cache/da21...` | 754 MiB | Since 23:00 | Updater cache | Yes | Yes, regenerable |
| 19 | `~/.codex/thread_history_1.sqlite` | 455 MiB | Since 23:00 | Codex user history | Yes | No, user data |
| 20 | `~/.cargo` / `~/.rustup` | 680 MiB / 1.5 GiB | | Toolchains | No | No (use cargo build-dir pruning per memory notes) |
| 21 | `~/Library/Application Support/semio` / `~/.local/share/semio` | 146 MiB / 736 MiB | | Repo stores | | No |
| 22 | `/private/tmp` | 155 MiB | | | | |
| 23 | `~/Downloads/librewolf-...dmg` | 131 MiB | | Attached, PID 46392 | | No, user file |

## Findings

1. The growth comes from disk images, not caches. Several `fixed.dmg` images under `.cache/b/` are attached read/write and still being written. Items 1, 4, 5 and 10 total about 32 GiB allocated. Item 1 grew by about 1 GiB in the four minutes I watched it, and item 4 was born at 01:23 today.
2. `~/.lv.asif` (14 GiB, attached r/w) was modified at 05:22 and is still growing. Together with item 1, it accounts for most of the free space lost since 23:00. I could not get a clean baseline, so the exact split of the 16 GiB is an estimate.
3. Nothing in the tree is a safe reclaim while the images are attached. Detaching or deleting them would break whatever process holds them, and I was told not to kill processes.
4. The safe-to-reclaim items are regenerable caches and temp output, totalling about 6 to 7 GiB: `semio-walk-image-*` temp dirs (about 1.9 GiB), `semio-repo` temp plans and seals (3.4 GiB, once no build runs), the Claude ShipIt update cache (721 MiB), the Google updater crx cache (754 MiB), the Codex and browser caches (about 2.4 GiB), and the rotated replica log (398 MiB).
5. There are no local APFS snapshots, so snapshots are not the cause.

## Recommended next steps (not executed)

- Find the owners of PIDs 72422, 73771, 73202, 4793, 6931 and 44386 and confirm which images are still needed, then detach the unused ones.
- Check whether `~/.lv/o/3f08` and `~/.lv.asif` are the same backing store before reclaiming either.
- Run `repo` cleanup for `semio-repo` temp output and the walk temp dirs once no repo process is active.
- Clear the regenerable caches listed above after confirming no related app is updating.
