# Worker Feedback Audit, 2026-12-07 ~21:50 (read-only)

Sources: `repo fleet status --json` (sections workers, offload, findings, cas), `wave-1127/status-1207-1250.md` (Update 20:45). No worker feedback files were modified in the last 3 h under `.cache/f` or `~/Library/Caches/semio` (only 5 schema files matched by name). Worker feedback therefore comes from the fleet status JSON.

## Worker table

| Worker | OS | Live state | Stage / last record | 12 h ok/failed/stalled | Blocker |
|---|---|---|---|---|---|
| g1-m01 | macos | ready | workspace, stage-failed exit 1 | 0/8/3 | Stage failure; hostname duplicate; disk 23 GiB free; swap 5 GB |
| g1-m02 | macos | ready | native | 0/1/3 | Tree lagging (13 files only on server); stalls |
| g1-m03 | macos | offline 4.1 h | workspace (last record ready) | n/a | Machine off; tree stale (1507 files only here) |
| g1-m04 | linux | working | tools, waiting memory-low hold | n/a | Memory hold; swap 8.9 GB; warden 449% CPU; unit over 1536 MB ceiling; tree diverged |
| g1-m05 | windows | working (backoff) | native, stage-failed exit 1 | 0/25/0 | Stage failure; collect request refused |
| g1-m06 | macos | ready | native, stage-failed exit 2 | 1/13/0 | Stage failure; tree diverged; unit over ceiling; backlog segment ENOENT |
| g1-m07 | macos | working | native | 11/9/0 | Hostname duplicate; status file reports stale launcher ("Source binding required") |
| g1-m08 | macos | working | workspace | 0/14/0 | Disk 10.6 GiB free; cache images 120 GB |
| g1-m09 | n/a | absent | n/a | n/a | Never provisioned |
| g1-m10 | macos | ready | workspace | 0/4/3 (1 timeout) | Disk 16 GiB free; stalls and timeout |
| g1-m11 | macos | working (backoff) | native, stage-failed exit 1 | 13/7/0 | Stage failure; unit over ceiling; status file reports 263 source-binding refusals |
| g1-m12 | macos | ready | native, stage-failed exit 2 | 0/23/0 | Stage failure; hostname duplicate |
| g1-m13 | macos | offline 50 h | workspace | n/a | Starved by memory, not restarted |
| g1-m14 | macos | ready | workspace, process vanished | 0/4/2 | Stage process vanished (no exit code) |
| g1-m15 | macos | ready | workspace | 0/8/0 | Warden not visible (no memory record) |
| g1-m16 | macos | ready | workspace | 0/4/1 | Warden interventions; status file says it is off (conflict, see below) |
| g1-m17 | macos | ready | workspace | 0/4/2 | Hostname duplicate; swap 6.7 GB; stalls |
| g1-m18 | macos | ready | workspace | 0/11/0 | Swap 6.2 GB |
| g1-server | n/a | n/a | n/a | n/a | Warden cancelled 7 operations (tsc, typecheck) |

Fleet counts: ready 10, working 5, offline 2, absent 1. Offload section: local 0, fleet 0 (no remote run in the window), fellBack 4077, refused 1041, lost 11, breaker-open 10.

## Blockers ranked by workers reporting

| # | Blocker | Workers | Status file coverage |
|---|---|---|---|
| 1 | No cross-machine success: 12 of 14 workers with a 12 h record have 0 or 1 ok | 12 | Covered: item 3 ("no cross-machine verdict or cache hit"), needs RX4d, RD1a, UC1a, RX3a/f, not live |
| 2 | Stage failure (exit 1/2) on workspace or native, plus one vanished process | m01, m05, m06, m11, m12, m14 (6) | NEW as a named cause. Closest: AP1a2/AP1c2/AP1d2 (apply read-back), not confirmed |
| 3 | Swap high (5 to 9 GB) | m01, m04, m17, m18 (4) | Partial: item 1 (fseventsd) said resolved, swap still high |
| 4 | Host name duplicate | m01, m07, m12, m17 (4) | Partial: operator action names m07/m12 only; m01 and m17 NEW |
| 5 | Offload fallbacks by reason: infrastructure 2600, unmapped-path 3566, not-portable 2054, pin-failed 676, no-idle-machine 230 | server-wide | NEW breakdown; item 3 covers the verdict only |
| 6 | Memory: unit over 1536 MB ceiling and not carved (semio_s_artifact_puzzle_5d_tests, semio_plugin_actor_input_decoder, semio_hub_stdio_image) | m04, m06, m11 (3) | NEW (WD1a covers kills, not carving) |
| 7 | Tree diverged or stale (replica) | m01, m03, m04, m06 (4) | Partial: item 7 (RP1e) names m05/m15 only |
| 8 | Offline or absent workers | m03, m09, m13 (3) | Covered: operator action (bring back m03, m13; provision m09) |
| 9 | Stale launcher, "Source binding required" | m07, m11 (2) | Covered: FX2 in progress, operator action (rebuild launcher). Not visible in live JSON refusal fields |
| 10 | Cache server overload (503) | server | Covered: item 4 (CS1, RX2a-e) |
| 11 | Low disk, cache images 95 to 171 GB | m01, m08, m10 (3) | NEW (DG1a is an integrity guard, not capacity) |
| 12 | Warden overhead 449% CPU | m04 (and m07 at 6%) | NEW |
| 13 | Memory hold on stage tools | m04 | Covered in part by WD1a |
| 14 | Backlog segment file missing (ENOENT) | m06 (backlog reader) | NEW |
| 15 | Sealed tree drifted (78 changes) | sealed section, info | NEW (info only) |

## NEW blockers (for coordinator)

1. Stage failures with exit 1 or 2 on workspace and native stages on 6 workers (m01, m05, m06, m11, m12, m14). Name the root cause; check whether it is AP1.
2. Offload fallback reasons: unmapped-path 3566, not-portable 2054, infrastructure 2600, pin-failed 676, no-idle-machine 230. Each needs an owner.
3. Units over the 1536 MB ceiling not on the carving list (m04, m06, m11).
4. Low disk with 95 to 171 GB of cache images on m01, m08, m10. Needs a capacity collector policy, not only DG1a.
5. Hostname duplicates on m01 and m17, not in the operator action list.
6. Replica divergence on m01, m04, m06 (not in RP1e).
7. Warden overhead 449% of one core on m04.
8. m06 backlog segment 000000000097.jsonl missing.
9. m14 stage process vanished with no exit code.
10. Conflict to verify: status file says m16 is off, live JSON says ready; and the "Source binding" refusals are not visible in live JSON (m11 shows stage-failed).
