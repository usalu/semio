# Worker memory balance (16 GB Mac minis, 2026-12-23, 21:47 to 22:28)

## Table

MB. Two machines have a live census (m18 21:59, m15 22:25); four are from records only (warden `memory.json` and `host.json`, about 22:28).

* `fp` = footprint (`top` MEM / warden `proc_pid_rusage`), includes compressed and swapped pages. `ram` = fp minus `top` CMPRS, the uncompressed part in memory. Only `ram` plus the kernel rows adds up to 16384.
* `rss` = resident set of a whole process group (warden `others`); it overlaps the fp rows where marked and is not added.
* No machine was strictly idle: every ready Mac held scheduler grants (m15 ran a `repo typecheck`). m20 (1 grant) was closest.

### Census machines

| Row | m15 fp | m15 ram | m18 fp | m18 ram |
|---|---|---|---|---|
| macOS wired (kernel) | | 1948 | | 2243 |
| macOS processes and user agents | 2478 | 499 | 2627 | 603 |
| replica daemon | 2849 | 757 | 3532 | 482 |
| sidecars (agent, pool, ready, graph, spool, fleet-*, compile-health, their children) | 1941 | 1126 | 1215 | 849 |
| warden, fleet boot, mesh, status, dashboard daemon | 178 | 100 | 155 | 96 |
| our bun jobs (tool runs, loaders, playground), cargo | 2200 | 1104 | 2627 | 1777 |
| MCP gateways | 0 | 0 | 0 | 0 |
| native MCP servers (`repo mcp`) | 160 | 2 | 131 | 4 |
| agent sessions (claude; no codex running) | 818 | 301 | 645 | 334 |
| Claude desktop app | 1447 | 893 | 1401 | 575 |
| git and shells started from the app | 892 | 47 | 217 | 66 |
| git fsmonitor daemons | 1302 | 642 | 1037 | 513 |
| disk image helpers (m15 4 images, m18 12) | 94 | 20 | 256 | 24 |
| browsers and other apps | 322 | 48 | 451 | 107 |
| the census itself (not idle load) | 818 | 628 | 774 | 647 |
| compressor (physical) | | 3634 | | 3579 |
| file-backed (mounted images included) | | 3229 | | 3239 |
| free | | 83 | | 91 |
| remainder: not attributed (pages in no queue, anonymous memory no process lists) | | 1323 | | 1155 |
| **total** | | **16384** | | **16384** |

In the sidecar row, a build-agent tree that the census could not split by role is included (m15 1562 fp).

### Record machines (footprint of daemon processes; other groups rss)

| Row | m20 | m13 | m11 | m14 (danger) | metric |
|---|---|---|---|---|---|
| replica daemon | 1402 | 2339 | 3772 | 1563 | fp |
| sidecars | 523 | 1118 | 677 | 822 | fp |
| warden | 190 | 247 | 112 | 148 | fp |
| our jobs listed in the daemon tree | 722 | 296 | 1214 | 1814 | fp |
| all managed subjects (overlaps jobs row) | 362 | 1550 | 3545 | 6102 | fp |
| Claude app with its sessions (processes) | 4423 (52) | 2443 (48) | 2248 (92) | 2459 (76) | rss |
| git fsmonitor | 208 | 1375 | 196 | 1843 | rss |
| Activity Monitor | | | | **3843** | rss |
| MCP, images, other apps | unmeasured | unmeasured | unmeasured | RustDesk 199 | |
| compressor (physical) | 3451 | 3028 | 5080 | 5944 | vm_stat |
| available (free and reclaimable, our formula) | 5301 | 7029 | 5066 | 3901 | vm_stat |
| remainder: wired and uncompressed process memory, unmeasured split | 7632 | 6327 | 6238 | 6539 | computed |
| total | 16384 | 16384 | 16384 | 16384 | |
| swap used | 643 | 1798 | 691 | 5078 | sysctl |

m14: 3.8 GB in one Activity Monitor, 1.8 GB in git fsmonitor and about 6.1 GB of managed jobs explain `guard` level, 5.9 GB compressed and 5.1 GB swap.

## Ours and avoidable, by GB per effort

| # | Item | Gain per machine | Effort | Note |
|---|---|---|---|---|
| 1 | Quit Activity Monitor on m14 | up to 3.8 GB rss, m14 only | one click | not ours; footprint unmeasured |
| 2 | git fsmonitor daemons | 1.0 to 1.8 GB (m13, m14, m15, m18) | small | a `fleet collect --what=fsmonitor-daemons` class exists (not run); why they grow is unmeasured |
| 3 | Quit the Claude app where no session is needed | 2.1 to 2.3 GB fp with sessions (m15, m18); 2.2 to 4.4 GB rss elsewhere | one click per machine | the user's decision |
| 4 | Stale `repo capacity run` tree on m18, 2.7 days old | about 0.5 GB fp, 0.1 GB ram | small | pid 97790 and children; check before ending |
| 5 | Sidecar processes and tool-run bun processes | 1.2 to 1.9 GB fp sidecars, 2.2 to 2.6 GB fp jobs | medium | idle share not measured |
| 6 | Replica daemon | 1.4 to 3.8 GB fp, 0.5 to 0.8 GB resident | large (engine) | largest single process of ours; most of it is compressed |
| 7 | Attached images and their helpers | 0.1 to 0.26 GB | small | |

MCP gateways were not running on m15 or m18 at census time (they were on m07: 599 and 218 MB fp).

## Agent sessions and the Claude app: idle time

How judged: `status` and `statusUpdatedAt` in the session's own `~/.claude/sessions/<pid>.json`, the modification time of its transcript, and CPU seconds gained in 20 s. Idle = status `idle`, since the later of the two times. No names, folders or content were read. Nothing was ended.

**Nothing measured has been idle for more than a day.**

| Machine | pid | age | footprint MB | state | idle for | CPU s (+20 s) |
|---|---|---|---|---|---|---|
| m15 | 8998 | 08:21:30 | 130 | busy | active | 92 (+0.09) |
| m15 | 31445 | 23:01:43 | 93 | idle | 4.3 h | 35 (+0.00) |
| m15 | 31980 | 23:01:30 | 117 | idle | 20.7 h | 73 (+0.00) |
| m15 | 32509 | 23:01:18 | 128 | idle | 0.0 h | 226 (+0.02) |
| m15 | 50892 | 01-19:59:45 | 357 | desktop app | not judged (CPU advancing) | 987 (+0.19) |
| m15 | 51093 | 01-19:59:36 | 211 | busy | active | 979 (+0.08) |
| m15 | 88634 | 03:51:37 | 132 | busy | active | 86 (+0.26) |
| m18 | 16177 | 22:42:48 | 167 | busy | active | 442 (+0.11) |
| m18 | 26955 | 22:39:36 | 115 | busy | active | 151 (+0.26) |
| m18 | 27499 | 22:39:28 | 131 | idle | 0.0 h | 194 (+0.01) |
| m18 | 76655 | 01-19:41:45 | 420 | desktop app | not judged (CPU advancing) | 1216 (+0.20) |
| m18 | 76718 | 12:37:12 | 107 | idle | 0.7 h | 55 (+0.00) |
| m18 | 91592 | 08:08:06 | 119 | busy | active | 105 (+0.15) |

* m15 pid 31980 is the longest idle (about 21 h); it passes one day around 01:00.
* No codex process on either; the newest codex transcript is over 2 days old.
* Other machines: idle time unmeasured (the census was refused or the worker was not promoted); records give only the Claude app total above.

## memory_pressure against our records

| Machine | `memory_pressure` free | our formula on the same `vm_stat` |
|---|---|---|
| m15 | 64 % = 10486 MB | 5173 MB |
| m18 (22:2x) | 63 % = 10322 MB | 5054 MB |
| m18 (21:59) | 63 % = 10322 MB | 5606 MB |

Our formula is free + max(inactive + speculative, file-backed + purgeable). The kernel figure is about 5 GB higher. Which pages it counts was not verified; do not switch records to it on this evidence.

## How it was measured

* `repo fleet run --on g1-mNN --memory=512 test-file <ticket>/memory-census-probe.ts (run under a test name)` runs `top`, `ps`, `vm_stat`, `memory_pressure`, `sysctl`, `hdiutil info` and reads the session records; read only. Loop: `memory-census-collect.sh`; analysis: `python3 -I memory-census-balance.py --list <census.txt>`.
* Most requests were refused (memory, headroom, cooling, promotion); only m15 and m18 answered.
* Raw data: `🗑️generated/memory-balance/`.
