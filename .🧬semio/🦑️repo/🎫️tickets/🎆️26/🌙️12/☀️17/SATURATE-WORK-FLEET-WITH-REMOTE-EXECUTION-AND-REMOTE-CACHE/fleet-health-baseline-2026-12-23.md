# Fleet health baseline, 2026-12-23

Read-only snapshot of hub g1-server and workers g1-m01..g1-m22. Sources: `repo fleet status --json --detail --language=en` (raw: `🗑️generated/health-baseline/fleet-status.json`), and `repo fleet mesh call <worker> status|log|stopped --language=en` (raw: `🗑️generated/health-baseline/<worker>.<verb>.txt`, exit codes in `exitcodes.txt`). Only one snapshot exists, so no growth rate can be computed; sizes below are absolute.

## Table

Units: disk in GiB (mesh value, fleet value only where mesh is missing), swap in MB (warden `swapUsedMegabytes`), checkpoint in MiB (`boot.facts.checkpoint`), journal in bytes (`boot.facts.journal`). "Attempts" is the fleet row attempts / `boot.state.attempts`. Stopped/zombies from `stopped` verb.

| Worker | Liveness / recorded / stage | Last record age | Stuck since (UTC) | Heartbeat age | Disk free (GiB) | Swap used (MB) | Uptime | Replica pid / age | Checkpoint | Journal (B) | Attempts (fleet / boot) | Stopped / zombies | Last warden alarm (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| g1-m01 | silent / waiting / native | 568819 s | 12-17 03:46 | 214 s | 12.63 | 635 | 65.3h | 85191 / 4.22h (daemon 88570) | 259MiB | 0 | 95 / 0 | stopped=0 zombies=0 | bun-eval 545 |
| g1-m02 | ready / ready / - | 103 s | - | 1 s | 13.76 | 746 | 163.5h | 98150 / 0.23h (daemon 98460) | 259MiB | 0 | 599 / 0 | stopped=0 zombies=0 | pool-child 722 |
| g1-m03 | ready / ready / - | 133120 s | 12-22 04:48 | 0 s | 13.50 | 2030 | 167.2h | 66894 / 6.94h (daemon 21560) | 255MiB | 0 | 234 / 0 | stopped=0 zombies=1 | pool-child 592 |
| g1-m04 | silent / backoff / native | 214161 s | 12-21 06:17 | 6 s | 87.20 | 3119 | 85.5h | 3590731 / 10.12h (daemon 3590731) | 257MiB | 0 | 2771 / 4 | stopped=0 zombies=3 | wasm-tool 7983 |
| g1-m05 | offline / running / native | 95482 s | 12-22 15:15 | 48162 s | 93.07 | - | 16.5h | no mesh data | 325MiB | 6857387 | 231 / 0 | stopped=0 zombies=0 | script 6145 |
| g1-m06 | offline / running / repo-mcp | 150200 s | 12-22 00:03 | 150200 s | 34.73 | 1401 | 142.0h | 21024 / 0.01h (daemon 21186) | 255MiB | 0 | 87 / 0 | stopped=0 zombies=0 | pool-child 935 |
| g1-m07 | ready / ready / - | 158 s | - | 18 s | 24.82 | 1009 | 136.4h | 66175 / 36.85h (daemon 85767) | 260MiB | 0 | 0 / 0 | stopped=0 zombies=0 | granted 988 |
| g1-m08 | ready / ready / native | 22 s | - | 2 s | no mesh data | 1122 | - | no mesh data | - | - | 2859 / - | no-data | script 1520 |
| g1-m09 | absent / None / - | - | - | - | no mesh data | - | - | no mesh data | - | - | 0 / - | no-data | - |
| g1-m10 | ready / ready / - | 1 s | - | 6 s | 41.88 | 1832 | 26.2h | 43679 / 14.66h (daemon 13048) | 257MiB | 0 | 41 / 0 | stopped=0 zombies=0 | - |
| g1-m11 | ready / ready / tools | 14 s | - | 0 s | 32.12 | 0 | 0.3h | 1316 / 0.27h (daemon 1691) | 258MiB | 0 | 16 / 0 | stopped=0 zombies=0 | - |
| g1-m12 | offline / waiting / dependencies | 125492 s | 12-22 06:55 | 125483 s | 15.10 | 888 | 91.3h | 88413 / - (daemon -) | 251MiB | 0 | 560 / 1 | stopped=0 zombies=1 | pool-child 238 |
| g1-m13 | ready / ready / tools | 2 s | - | 4 s | no mesh data | 2927 | - | no mesh data | - | - | 16 / - | stopped=0 zombies=0 | vite 751 |
| g1-m14 | ready / ready / native | 12 s | - | 1 s | 17.17 | 2900 | 141.4h | 82249 / 0.65h (daemon 15884) | 257MiB | 0 | 160 / 0 | stopped=0 zombies=0 | foreign-git-read 1553 |
| g1-m15 | ready / ready / - | 31 s | - | 8 s | 30.48 | 2004 | 65.8h | 5694 / 13.31h (daemon 34578) | 259MiB | 0 | 0 / 0 | stopped=0 zombies=0 | granted 4547 |
| g1-m16 | ready / ready / - | 3 s | - | 2 s | 20.90 | 1512 | 163.5h | 80984 / 22.48h (daemon 62878) | 255MiB | 0 | 648 / 1 | stopped=0 zombies=0 | granted 5835 |
| g1-m17 | working / waiting / native | 29 s | - | 6 s | 29.33 | 1591 | 141.4h | 18605 / 24.88h (daemon 88433) | 257MiB | 0 | 10 / 0 | stopped=0 zombies=0 | pool-child 790 |
| g1-m18 | ready / ready / - | 3 s | - | 4 s | 20.86 | 1294 | 141.4h | 39519 / 27.00h (daemon 38023) | 256MiB | 0 | 2851 / 1 | stopped=0 zombies=0 | test 407 |
| g1-m19 | offline / running / repo-mcp | 1288437 s | 12-08 19:52 | 1288444 s | no mesh data | 1044 | - | no mesh data | - | - | 14 / - | no-data | - |
| g1-m20 | ready / ready / native | 19 s | - | 5 s | 18.60 | 691 | 98.4h | 47413 / 0.02h (daemon 65821) | 302MiB | 34902289 | 3045 / 1 | stopped=0 zombies=0 | script 499 |
| g1-m21 | ready / ready / workspace | 5 s | - | 20 s | 111.29 | 2405 | 97.1h | 71362 / 27.45h (daemon 89161) | 256MiB | 0 | 0 / 0 | stopped=0 zombies=0 | local-unit 1801 |
| g1-m22 | working / waiting / native | 9 s | - | 2 s | 42.46 | 2131 | 97.1h | 98434 / 27.41h (daemon 99687) | 259MiB | 0 | 12 / 0 | stopped=0 zombies=0 | - |

Mesh status/log/stopped outcomes: g1-m08 status=err:ssh: connect to host 192.1 log=err:ssh: connect to host 192.1 stopped=err:ssh: connect to host 192.1; g1-m09 status=err:{'key': 'mesh.peer-unreach log=err:{'key': 'mesh.peer-unreach stopped=err:{'key': 'mesh.peer-unreach; g1-m13 status=err:no-data log=ok stopped=ok; g1-m19 status=err:{'key': 'mesh.peer-unreach log=err:{'key': 'mesh.peer-unreach stopped=err:{'key': 'mesh.peer-unreach

## Largest growth / anomalies

Largest values in this snapshot (growth not measurable):
- Checkpoint: g1-m05 325 MiB (journal 6.86 MB, the largest journal); g1-m20 journal 34.9 MB (checkpoint 302 MiB).
- Largest log files: g1-m12 service 17.4 MB; g1-m21 service 13.6 MB; g1-m16 service 15.4 MB; g1-m14 sidecars/build-agent.log 4.1 MB, g1-m14 service 11.7 MB; gate.jsonl peaks g1-m17 8.9 MB.
- Warden process alarms (MB): g1-m04 wasm-tool 7983; g1-m16 granted 5835; g1-m05 script 6145; g1-m15 granted 4547; g1-m21 local-unit 1801.
- Swap used (MB): g1-m04 3119; g1-m21 2405; g1-m03 2030; g1-m15 2004.
- Attempts: g1-m20 3045; g1-m08 2859 (unreachable); g1-m18 2851; g1-m04 2771 (boot attempts 4).

Anomalies:
- Offline/no record for hours: g1-m19 last record 14.9 days (mesh: peer not in roster); g1-m12 heartbeat 34.9 h, stage dependencies, stage native retry failing (exit 1); g1-m05 heartbeat 13.4 h; g1-m06 heartbeat 41.7 h, level guard, hold True.
- Stuck readiness: g1-m01 readiness silent 6.6 days, record waiting in stage native; g1-m04 backoff, readiness loop stopped with status 1, record age 2.5 days.
- Zombies: g1-m04 3 defunct children (sd_festival, sd_espeak-ng-mb, sd_openjtalk); g1-m03 1 (pid 70813); g1-m12 1 (pid 23670). No stopped processes on any reachable worker.
- Stalls above 300 s in boot status: g1-m02, g1-m05, g1-m06, g1-m10, g1-m11, g1-m12, g1-m15 (903707 ms), g1-m16, g1-m17, g1-m21, g1-m22.
- Unreachable via mesh: g1-m08 (ssh connection refused), g1-m09 (not in roster, never wrote a readiness record), g1-m19 (not in roster). g1-m13 status call timed out at 45 s; its log and stopped calls succeeded.
- Fault strings: g1-m16 dependencies cache needs 27890 MiB, host has 19040 MiB free; g1-m14 and g1-m20 compile/promote errors; g1-m11 port.withJournal is not a function.
- Fleet warnings: disk below 24 GiB on m02, m13, m14, m16, m18, m20 (fleet values, not in mesh status); duplicate host names (m02/m19/m20, m15/m18); warden overhead 7% of one core on the hub.
