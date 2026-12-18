# 🐧️ g1-m04: Linux Workstation Out of Disk

g1-m04 is not a Mac mini: it is `ueli-workstation-lin-1` (Arch/btrfs, user `deck`, 464 GiB volume).

| Fact | Value |
|---|---|
| Free | 1.6 GiB (fleet floor 24 GiB) |
| Used | 449.1 GiB, of which the gate census accounts only 50.9 GiB under `/home/deck` |
| Unaccounted | ~398 GiB outside the census (system paths or btrfs snapshots) |
| Fleet-reclaimable tiers | worktree cache 1.0 GiB, retained births 0.4 GiB, build views 0.1 GiB: not enough to reach the floor |
| Largest home rows | `.cache` 8.2 GiB, `.var` 6.7 GiB, `.codex` 6.1 GiB, `Thunderbird_profile_backup.zip` 4.8 GiB, tar backups 3.2 GiB |
| SSH | port 22 refused; the gate verb set has no disk-reclaim verb beyond the readiness supervisor's own tiers |
| Native stage | `pacman` needs root (base-devel, pango, …); the store offers no Linux native binary, so the replica runs from the worktree and is killed after 120 s event-loop stalls (exit 137) |

The fleet must not delete the owner's personal data (backups, mail profiles, app folders) on a personal workstation, and the ~398 GiB is outside what any fleet tier owns. The operator must free space (likely `btrfs subvolume list /` snapshots) and grant `pacman` privileges once; until then m04 stays blocked on disk and native toolchain.
