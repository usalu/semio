# 🚪️ g1-m03's demand and g1-m17 as a helper for small units

30 December 2026, 23:35. Records of the hub and the fleet store only.

## What came to g1-m17 when its mark was off

| Job | Time |
|---|---|
| 50b7dd24 | 23:15:11 |
| 082f195b, 71c6c0eb | 23:24:02, 23:24:04 |
| 0140da51, 1e7d381d, 10fe6fa5 | between 23:25:45 and 23:26:07 |

- All from g1-m03. Their size was not recorded. Two units of g1-m03 that my watcher saw on g1-m18 at 23:20 and 23:21 had 488 and 452 MB; one compiling at home at 23:29 held 1,102 MB.
- Inferred: single Rust units of the work on g1-m03. Its process list shows a `dev mcp stdio os` start with a Cargo build and scripts of the ticket PLANT-STAFFAGE-…; one Claude session is working there, one Codex session idle. So it is somebody's work or an agent's, not a routine of ours.
- They do NOT wait. A unit that finds no room is turned away and compiled at home at once (waiting time 0 ms for all 408 of today). Reasons: no room 395, not portable 12, unmapped path 1. On a worker: 1.
- A unit takes 4.3 s at home on average, 1,766 s for all 407 measured today. What a helper gives is mainly memory: g1-m03 could grant 111 MB at 23:29, with two interactive commands waiting for 18 s.

## Could g1-m17 serve them?

Without harm to its files: yes, by reading. The worker confines a unit to its own area (its registration says `confinement: full`), and nothing needs a restart.
With today's mark: no. Open means open for every unit of any size, several at once; its grantable memory swings between 0.5 and 3.4 GB within minutes, and the hub's graph read needs the same memory there.

Limits, once `a-closed-machine-takes-small-units` is live (`drain open g1-m17 --small=1`):
- compile units only, ONE at a time, at most 1,024 MB; tests, type checks, Cargo and fleet runs stay shut
- open only with 20 GiB of free disk, 4 GB available, calm memory, no local job waiting, publishing pass below 30 s for 30 minutes
- close at once: disk below 15 GiB (it fell from 28.1 to 25.6 GiB between 22:33 and 23:28), memory not calm, a local job waiting longer than 60 s, publishing pass above 60 s, other start of the sync process, records older than 5 minutes
- first two hours watched, then the figures
