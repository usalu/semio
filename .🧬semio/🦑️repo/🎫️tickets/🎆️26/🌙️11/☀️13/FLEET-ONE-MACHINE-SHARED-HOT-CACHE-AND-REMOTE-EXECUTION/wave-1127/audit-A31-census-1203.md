# 🧾 Audit A31 Fleet Census (Wave 1203)

Verdict: DEGRADED. Only 1 of 15 expected workers is Ready (g1-m01). The m01 `cache.skip.upload-entry-gone` rate fell from 2,986/h at A30 to 0/h in the last hour. Three ppid-1 bun orphans older than 6 h exist, and the parent of the live cache server (pid 76324) is one of them. The cache server's physical footprint is 3.2 GB, not 11 GB, but its RSS is still creeping up and the bound is not proven. No grant or lease has a dead owner.

Read-only snapshot taken 2026-12-03 14:10–14:13 CET. Sources: `repo fleet status` (text and `--json`, saved to the scratchpad), `repo fleet status --detail --origin=g1-m01`, `repo capacity status`, `repo leases status`, `repo cache cas status`, `repo cache status`, `uptime`, `memory_pressure`, `df -h`, `hdiutil info`, `ps`, `footprint`. Nothing was edited or killed. Six of 16 fleet sources failed to answer within 5 s (backlog, storage, fleet, workers, memory, rates), so some fleet figures are partial.

## 1. Workers: Ready and blocker

Ready: **1 of 15** (A30: 8 of 16). The fleet expects 15 workers; g1-m11 and g1-m14 are missing, and g1-m09 has no record.

| Origin | Liveness | Stage (attempt, failed runs) | Blocker |
|---|---|---|---|
| g1-m01 | ready, healthy | workspace 5/5 (5) | none |
| g1-m02 | working | workspace 5/5 (4, 4) | not Ready yet, in workspace stage |
| g1-m03 | working | workspace 5/5 (11, 4) | not Ready yet, in workspace stage |
| g1-m04 | working | workspace 5/5 (49, 3) | not Ready yet, in workspace stage |
| g1-m05 | working | tools 4/5 (195, 18) | stuck in tools stage; 18 failed runs, the worst on the fleet |
| g1-m06 | working | workspace 5/5 (7, 5) | not Ready yet, in workspace stage |
| g1-m07 | working | workspace 5/5 (7, 7) | not Ready yet, in workspace stage |
| g1-m08 | working | workspace 5/5 (33, 5) | not Ready yet, in workspace stage |
| g1-m09 | absent | no record | never wrote a readiness record |
| g1-m10 | working | workspace 5/5 (15, 7) | not Ready yet, in workspace stage |
| g1-m11 | silent | workspace 5/5 (65, 3) | readiness beat 10,036 s (2.8 h) stale |
| g1-m12 | working | workspace 5/5 (16, 5) | not Ready yet, in workspace stage |
| g1-m13 | working | workspace 5/5 (8, 2) | not Ready yet, in workspace stage (A30 had it refusing on source) |
| g1-m14 | offline | workspace 5/5 (3, 1) | last record 18,116 s (5.0 h) old; machine off or unreachable |
| g1-m15 | working | workspace 5/5 (28, 6) | not Ready yet, in workspace stage |
| g1-m16 | working | workspace 5/5 (5, 6) | not Ready yet, in workspace stage |

The fleet is 1 running run, 0 blocked, 0 waiting. Alerts: 2 (g1-m14 no sign of life; 15 expected vs 13 present). Warnings: 24, including the warden not being visible on g1-m01 and a stale readiness beat on g1-m11.

## 2. Offload and fallback counts, 24 h (rate windows, fleet)

Rate windows are 15 min / 60 min / 24 h. The summary line in `fleet status` (9,775 out, 1,012 refused, 3,413 fell back) does not match the 24 h rate window (2,599 out, 559 refused, 3,545 fell back). The summary is not labelled with a window, so the rate figures are used here.

| Outcome | 15 min | 60 min | 24 h | Cause (24 h) |
|---|---|---|---|---|
| Offloaded out to fleet | 306 | 306 | 2,599 | n/a |
| Fell back to local | 15 | 15 | 3,545 | infrastructure fault 3,538 |
| Refused by worker | 34 | 34 | 559 | exec.refused, mostly g1-m02 and g1-m16 |
| Declined | 15 + 31 + 46 | same | 3,542 infra, 533 queue-timeout, 548 other | infrastructure dominates |

Declines by cause in the summary (window not labelled, so indicative only): local-slot 31,549; cheap 19,675; unmapped-path 3,566; infrastructure 1,974; not-portable 1,758; unmeasured 1,435; pin-failed 676; queue-timeout 253; worker-policy 235; no-idle-machine 220; incomplete-inputs 181; deadline 108; unreadable-input 53; path-dependent-output 42; inputs-too-large 27; final-wait 26; requeue 25; operation-lost 11; no-endpoint 3; toolchain-missing 1.

Remote cache, 60 min: CAS hits 40,589, CAS puts 12,592, CAS misses 12,264; action-cache hits 2,366, misses 1,195, puts 734. Units compiled 1,178, stored 367, skipped 768.

## 3. m01 `cache.skip.upload-entry-gone`

- At A30: 2,986 per hour.
- Now: **0 in the last 15 min, 0 in the last 60 min**, 9,318 over 24 h (an average of about 388/h).
- The skip did not disappear; it moved. m01's skips are now `any other reason` at 792/h (fleet 768/h in 60 min, 2,921 in 24 h). That cause needs a look before anyone treats the m01 cache skip as fixed.

## 4. Orphaned processes (ppid 1, bun/cargo/rustc, older than 6 h)

Not killed. Only bun orphans were found. No cargo or rustc orphans older than 6 h.

| PID | Elapsed | RSS | Command (short) | Note |
|---|---|---|---|---|
| 8026 | 01-03:56:12 | 15 MB | bun `…/semio/framework/…` | parent of cache server 76324 |
| 8025 | 01-03:56:12 | 14 MB | bun `…/semio/framework/…` | parent of 67395 (31 min old) |
| 8024 | 01-03:56:12 | 14 MB | bun `…/semio/framework/…` | parent of worker chain 1952, 2385, 2386, 2387, 2388 |
| 874 | 08-12:54:01 | 89 MB | bun `./script.ts relay --peers g2=…,g3=…,g4=…` | relay daemon, 8+ days |

Also ppid 1 but under 6 h (excluded): 90655 (3 h), 21419 (4 h), 41370 (56 min).

## 5. Leases and grants whose owner is dead

None found. Every grant and lease is owned by live processes:

- Leases: 5 held, 0 waiting, 0 deadlock cycles, all owned by pid 41490 (alive, 56 min, parent 41371 alive).
- Capacity grants: pid 41490 (two exec grants, 3,738 and 7,476 MB reserved) and pid 41371 (one show grant, 3,072 MB reserved, 5,609 MB used). Both alive.
- The show run 41371 has been running 54 min with `owners 0 of 4104 · progressing`. Its owner count has not moved; this is worth watching but is not a dead owner.

## 6. Cache server and footprint

- Cache server: pid **76324** (CAS pin `remote-cache-live-76324`, 27.33 GiB pinned, 79,920 objects). Its parent is orphan 8026.
- Physical footprint: **3,204 MB, peak 3,510 MB**. RSS 4.5 GB.
- RSS trend: 4,531,536 KB then 4,546,384 KB over a 20 s sample (about +45 MB/min). Earlier it was 4.30 GB at 23 min elapsed. It is not at 11 GB, but it is still growing and there is no evidence yet that it is bounded. Recheck footprint in 30 min.
- The CAS store itself is bounded: 30.2 GiB used against a 56.5 GiB held cap (60 GiB effective), high-water 51.8 GiB, low-water 43.1 GiB, hard reserve 9.9 GiB, 38.4 GiB free.

## 7. Top processes

Top 15 by CPU (from `ps -axo pid,ppid,etime,%cpu,rss,command -r`):

| PID | PPID | Elapsed | %CPU | RSS MB | Command (short) |
|---|---|---|---|---|---|
| 272 | 1 | 08-12:54 | 129.4 | 0.4 | nfsd |
| 76324 | 8026 | 23:15 | 111.8 | 4,300 | bun, cache server |
| 4093 | 4091 | 01:05 | 90.5 | 15 | bfs (Spotlight-style find helper) |
| 6201 | 6199 | 00:23 | 89.0 | 16 | bfs |
| 70554 | 923 | 28:39 | 76.1 | 2,891 | bun, fleet entry boot.mjs run |
| 6680 | 6679 | 00:04 | 54.5 | 154 | git grep (repo tickets) |
| 65874 | 1 | 01-04:20 | 32.7 | 9.8 | fseventsd |
| 6711 | 6709 | 00:02 | 28.3 | 6 | ugrep |
| 6103 | 6100 | 00:27 | 26.2 | 11 | ugrep |
| 95162 | 95160 | 06:56 | 25.6 | 503 | Claude Code CLI (opus) |
| 1762 | 1758 | 02:28 | 19.0 | 0.9 | cp -cR (U1 boot copy of framework) |
| 5462 | 5460 | 00:44 | 17.8 | 12 | ugrep |
| 5745 | 5740 | 00:36 | 16.0 | 2 | grep -rIl |
| 46082 | 1 | 08:29:56 | 15.4 | 33 | mds (Spotlight) |
| 41490 | 41371 | 54:39 | 13.5 | 2,722 | bun, show run child (lease holder) |

Top 5 by RSS, with `footprint -p` (phys footprint / peak):

| PID | RSS | Phys footprint | Peak | What |
|---|---|---|---|---|
| 76324 | 4.5 GB | 3,204 MB | 3,510 MB | cache server |
| 70554 | 2.8 GB | 1,308 MB | 2,323 MB | fleet entry bun |
| 41490 | 4.1 GB (was 2.8 GB 20 s earlier) | **5,456 MB** | **9,795 MB** | show run child, the largest physical footprint on the host |
| 98278 | 946 MB | 1,028 MB | 1,254 MB | Claude renderer |
| 8767 | 575 MB | n/a | n/a | exited before footprint ran (10 s old) |

Note: 41490 is not the cache server, but it has the largest physical footprint (5.4 GB now, peaking at 9.8 GB) and is the process holding every lease.

## 8. Host

- Load: 71.1 / 45.9 / 33.0 on 10 cores. Fleet snapshot earlier showed 60.8.
- Memory: 76 % system free (`memory_pressure`), pressure normal. Host available 13,260 MB of 32,768 MB, 9.2 GB above the 4 GB floor. Swap 1,427 MB. 3 grants, 0 waiting.
- Disk: system volume `/` has 103 GiB free. `~/.cache/semio/cas` has 40 GiB free (53.5 % used). Two CoreSimulator volumes are nearly full: `xrOS_23O470` has 360 MiB free (98 %) and `iOS_23F77` has 444 MiB free (98 %).
- Mounted disk images: 23 (`hdiutil info | grep -c image-path`).
- Cache ledger: graph partition image is 27 GiB while only 6 GiB is declared; "recreate pending" (derived data, rebuilt cold once).

## Summary

- Ready workers: 1 of 15 (g1-m01). The others are in workspace stage, except g1-m05 (stuck in tools), g1-m11 (silent), g1-m14 (offline), g1-m09 (absent).
- m01 `upload-entry-gone`: 0/h now versus 2,986/h at A30, but the skip has moved to `any other reason` at about 792/h.
- Orphans: bun pids 8024, 8025, 8026 (4 days) and 874 (8+ days). No cargo or rustc orphans older than 6 h.
- Dead owners: none.
- Cache server 76324: 3.2 GB physical, not 11 GB, but RSS is still climbing; bound unproven.
