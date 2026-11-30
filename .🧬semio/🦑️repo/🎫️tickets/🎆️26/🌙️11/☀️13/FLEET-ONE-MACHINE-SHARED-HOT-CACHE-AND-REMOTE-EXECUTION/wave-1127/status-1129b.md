# Fleet Status Snapshot 1129b (2026-11-29 15:52 CET), Lane A21 of Wave 1127

Read-only snapshot from `repo fleet status --json` (5.7 s, ok) and `/Users/Shared/semio-store/v1/origins/<origin>/`. Raw JSON kept at `🗑️generated/fleet-status-1129b.json`.
Baselines: `brief.md` "Live state" 00:00 11/27 and `HANDOVER-1127.md` "State 07:06" (11/27). Those are about 2.5 days older, so trends are coarse.

## Per-origin table

"Head agrees" = origin `head.json` segment and bytes equal the coordinator's `attest.json` cursor. "Ready since" is not in the store; `ready.json` was last written 15:50-15:52 for every origin, so it is shown as n/a.

| Origin | Platform | State | Stage / attempt | Memory level / avail MB / swap MB | Pool (state, run/slots) | Head agrees | Last refusal reasons |
|---|---|---|---|---|---|---|---|
| g1-server | macos | absent (coordinator, pool idle) | - | n/a (no memory.json) | idle, 0/0, nothing-fits (needs 1324 MB, floor 4096) | yes (seg 277) | watchdog ended code; self-check Export missing (systemdPriorityLines) |
| g1-m01 | macos | working (backoff) | workspace / 6, exit 1 | calm / 7778 / 706 | pulling, 1/7 | yes | self-check Export missing (indexCertifiedV1); daemon not ready after 900 s |
| g1-m02 | macos | working | workspace / 3 | danger / 3719 / 2720 | idle, 0/3 | yes | watchdog ended code; daemon not ready |
| g1-m03 | macos | ready | - | guard / 6088 / 3135 | idle, 0/0, nothing-fits (needs 800 MB, floor 2048) | yes | watchdog ended code |
| g1-m04 | linux | working | tools / 35 | guard / 6146 / 8118 | pulling, 1/3 | yes | watchdog ended code; daemon not ready |
| g1-m05 | windows | working | workspace / 10 | calm / 43558 / no swap metric | idle, 0/16; 6 failed | yes | watchdog ended code; worktree exit 1 |
| g1-m06 | macos | working | workspace / 13 | guard / 4846 / 2158 | pulling, 0/4 | yes | watchdog ended code |
| g1-m07 | macos | ready | - | danger / 3200 / 7009 (swap out 6.8 MB/s) | idle, 0/1 | yes | watchdog ended code; daemon not ready; last native stage exit 127 |
| g1-m08 | macos | working | workspace / 1 | danger / 3844 / 3500 | idle, 0/0, nothing-fits (needs 800 MB) | yes | none |
| g1-m09 | - | absent (USER: never provisioned) | - | - | no store state (fleet-auth.json only) | n/a | - |
| g1-m10 | macos | ready | - | calm / 4125 / 2585 | idle, 0/4 | yes | daemon not ready |
| g1-m11 | macos | ready (tree diverged) | - | calm / 6255 / 1575 | idle, 0/0, nothing-fits (needs 497 MB); 98 claimed, 2 failed | yes | none |
| g1-m12 | macos | ready | - | guard / 3860 / 2177 | idle, 0/2 | yes | none |
| g1-m13 | macos | ready | - | guard / 4763 / 3118 | idle, 0/0, nothing-fits (needs 1471 MB) | yes | ENOSPC in self-check mkdtemp (/var/folders) |
| g1-m14 | macos | ready (tree diverged) | - | calm / 8916 / 930 | pulling, 1/6 | yes | none |
| g1-m15 | macos | ready (tree diverged) | - | calm / 5955 / 616 | idle, 0/0, nothing-fits (needs 1515 MB) | yes | none |
| g1-m16 | macos | ready flag, stage residue workspace / 7 | workspace / 7 | calm / 5787 / 1140 | pulling, 0/3 | yes | none |

Notes: m16 reports ready=true but still carries a workspace stage record (attempts 7). m13, m14 and m15 all report host name `Mac.fritz.box` (duplicate LocalHostName, see blocker 4).

## Fleet totals (15:52)

- Workers: ready 9 (m03 m07 m10 m11 m12 m13 m14 m15 m16), working 6 (m01 m02 m04 m05 m06 m08), offline 0, absent 2 (g1-m09, g1-server).
- Offload (cumulative counters): out 8175, refused 910, fellBack 3172. Top reasons: local-slot 25123, cheap 11284, unmapped-path 3504, infrastructure 1762, not-portable 1233, unmeasured 1145, pin-failed 676, worker-policy 235, no-idle-machine 187, queue-timeout 184.
- Remote cache (cumulative): hits 24.40M, misses 13.92M (63.7% hit). Last hour: CAS hit 195.5k / miss 64.2k (75%); AC hit 59.0k / miss 49.0k (55%). Last 24 h skip reasons (five sampled origins only): key-incomplete 591, other 311, path-dependent 98; remote refused 5.
- CAS: 93.8 GB used of 102.8 GB effective cap (91%; raw cap 256 GiB). Above the 92.5 GB high watermark, below the 77.1 GB low watermark target. Last collection 854 s ago.
- Host disk (this machine, `df -h /`): 82 GiB available of 926 GiB (14% used). Fleet status shows 88.7 GB host free, floor 16.1 GB, over 0.
- Coordinator: load 54.72 / 43.04 / 38.62 (10 cores). Swap 20004 MB used of 21504 MB (1.5 GB free). Memory 6.3 GB available of 32 GB, pressure warn, spare -1715 MB.
- Running: pid 24443 cargo, age 303620 s (3.5 days, `who` unknown). pid 70770 show/owners 430/5475, ETA 104040 s, under-reserved (uses 11.7 GB, 3 GB admitted).
- Monitoring: backlog reader `source-failed` (no answer in 5 s); 15 sources, 27.7 s total. Generation null, sealed mode live.

## Comparison

| Metric | 00:00 11/27 (brief) | 07:06 11/27 (handover) | 15:52 11/29 (now) |
|---|---|---|---|
| Ready | 8 | 11 of 14 | 9 of 17 |
| Working | 6 | - | 6 |
| Absent | 2 (m09, g1-server) | m09 | 2 (m09, g1-server) |
| Offload out / refused / fellBack | 6531 / 895 / 3029 | 494 out per 15 min at 06:25 | 8175 / 910 / 3172 (+1644 / +15 / +143) |
| Unit-cache miss reasons | m01 spool-full 27.9k, upload-entry-gone 18.0k | skip storm 0 | key-incomplete 591 and path-dependent 98 per 24 h; old counters no longer exported |
| Swap-high / danger | swap-high m03 m04 m07 m08 m10 | - | danger m02 m07 m08; guard m03 m04 m06 m12 m13 |

Ready dropped from 11 at 07:06 to 9 now. m02, m06 and m08 moved from ready to working. m04 (Linux) and m05 (Windows) are still not ready, as at 07:06. m09 is still absent and needs the user.

## Top 5 remaining blockers to development speed

1. Worker memory and swap. Danger on m02 (3.7 GB avail, 2.7 GB swap), m07 (3.2 GB, 7.0 GB swap, swap-out 6.8 MB/s) and m08 (3.8 GB, 3.5 GB swap). Guard on m03, m04, m06, m12, m13. Fleet attention: nine workers refusing with no-headroom. Pool nothing-fits on m03, m08, m11, m13, m15 and g1-server (needs 497 to 1515 MB above the floor). Coordinator swap at 20 GB of 21.5 GB. Source: fleet-status `attention` and `workers.rows`; origin `memory.json`, `pool.json`.
2. Workspace stage failures and daemon start. m01 workspace stage-failed after 6 attempts (exit 1, tree diverged). m04 tools is at attempt 35. Refusal counts: 12 "watchdog ended this code while it was new", 5 "daemon not ready after 900 s", 2 "watchdog fell silent", plus self-check Export-missing errors (indexCertifiedV1, systemdPriorityLines) on m01 and g1-server. Source: origin `refused.json` and `ready.json`.
3. Disk and CAS. Worker-disk-low on m03 (18.6 GiB free of 228 GiB; cache images 144.6 GiB), m06, m07, m08, m13. m13 self-check refused with ENOSPC. CAS at 91% of effective cap and above high watermark. Source: `findings` worker-disk-low, `cas`, m13 `refused.json`.
4. Worker identity and tree state. Five of 16 worker trees diverged (m01, m11, m14, m15, m16), m05 lagging. Duplicate hostname `Mac.fritz.box` on m13, m14, m15, so the user action `repo fleet hostname apply` is still open. Source: `workers.rows.tree`, `findings` worker-host-name-duplicate.
5. Offload declines and cache skips. local-slot (25.1k) and cheap (11.3k) decline most offloads. Fellbacks grew by 143 since 00:00, and not-portable is 1233. Cache skips are mostly key-incomplete (591 per 24 h). Source: fleet-status `offload.reasons`, `rates.origins`. Related: the backlog reader times out and the coordinator runs a 3.5-day-old cargo (pid 24443).

## Trend log

Dated sections for the 30-minute repeats are appended below by the background snapshot job.

## Snapshot 11-29 16:23 (+30 min)
- Workers ready 9, working 6, offline 0, absent 2
- Offload out 8175, refused 910, fellBack 3172; top reasons local-slot 25259, cheap 11284, unmapped-path 3505, infrastructure 1762
- Remote cache cumulative hit 24552896, miss 13969558; CAS 42.6 GB of 108.4 GB effective cap
- Coordinator memory avail 10646 MB, swap used 21042 MB, load 28.88
- Workers at danger/guard: g1-m01(danger), g1-m03(guard), g1-m04(danger), g1-m07(guard), g1-m08(guard), g1-m10(guard), g1-m12(guard)
- Findings: worker-disk-low, worker-memory-tight, worker-warden-intervened, under-reserved, worker-disk-low, worker-host-name-duplicate, worker-memory-tight, worker-swap-high, worker-warden-overhead, ticket-tool-output
- Host disk: 136Gi free of 926Gi
- Uptime: 28.25 30.48 34.39
- total = 22528.00M  used = 21042.88M  free = 1485.12M  (encrypted)

## Snapshot 11-29 16:53 (+60 min)
- Workers ready 9, working 6, offline 0, absent 2
- Offload out 8176, refused 910, fellBack 3172; top reasons local-slot 25275, cheap 11284, unmapped-path 3505, infrastructure 1762
- Remote cache cumulative hit 24852381, miss 14041829; CAS 54.6 GB of 109.8 GB effective cap
- Coordinator memory avail 10786 MB, swap used 20898 MB, load 18.2
- Workers at danger/guard: g1-m03(guard), g1-m04(danger), g1-m15(guard)
- Findings: worker-memory-tight, under-reserved, worker-disk-low, worker-host-name-duplicate, worker-memory-tight, worker-swap-high, worker-warden-overhead, ticket-tool-output, worker-absent, worker-warden-observing
- Host disk: 125Gi free of 926Gi
- Uptime: 18.20 22.17 25.64
- total = 22528.00M  used = 20898.88M  free = 1629.12M  (encrypted)

## Snapshot 11-29 17:23 (+90 min)
- Workers ready 9, working 6, offline 0, absent 2
- Offload out 8176, refused 910, fellBack 3172; top reasons local-slot 25275, cheap 11284, unmapped-path 3505, infrastructure 1762
- Remote cache cumulative hit 25105645, miss 14098662; CAS 46.2 GB of 108.4 GB effective cap
- Coordinator memory avail 8621 MB, swap used 20826 MB, load 22.47
- Workers at danger/guard: g1-m01(guard), g1-m02(danger)
- Findings: worker-disk-low, worker-memory-tight, memory-pressure, under-reserved, worker-disk-low, worker-host-name-duplicate, worker-memory-tight, worker-swap-high, worker-warden-absent, worker-warden-overhead, ticket-tool-output
- Host disk: 132Gi free of 926Gi
- Uptime: 24.28 23.87 24.71
- total = 22528.00M  used = 20826.88M  free = 1701.12M  (encrypted)

## Snapshot 11-29 17:53 (+120 min)
- Workers ready 9, working 6, offline 0, absent 2
- Offload out 8177, refused 910, fellBack 3172; top reasons local-slot 25277, cheap 11287, unmapped-path 3505, infrastructure 1762
- Remote cache cumulative hit 25357570, miss 14151736; CAS 44.1 GB of 100.4 GB effective cap
- Coordinator memory avail 5987 MB, swap used 22921 MB, load 42.39
- Workers at danger/guard: g1-m02(guard), g1-m04(guard), g1-m06(danger), g1-m07(guard), g1-m12(guard), g1-m13(guard)
- Findings: worker-disk-low, worker-memory-tight, worker-warden-intervened, memory-pressure, under-reserved, worker-disk-low, worker-host-name-duplicate, worker-memory-tight, worker-swap-high, worker-warden-overhead, ticket-tool-output
- Host disk: 125Gi free of 926Gi
- Uptime: 41.96 35.29 31.10
- total = 24576.00M  used = 23732.00M  free = 844.00M  (encrypted)
