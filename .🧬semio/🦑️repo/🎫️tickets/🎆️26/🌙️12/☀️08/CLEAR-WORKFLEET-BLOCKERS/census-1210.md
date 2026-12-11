# 📋 Fleet Blocker Census 2026-12-10 (lane AU, read-only)

Taken 03:41 to 03:43 CET on 12/10 by lane AU. No code edited, no git mutation, no sub-agents, nothing built or tested.
Raw captures: `🗑️generated/au/status-<origin>.txt` (text, `SEMIO_LANGUAGE=en repo fleet status --origin=<id>`), `🗑️generated/au/workers-<origin>.json` (`repo fleet status --json --origin=<id> --section=workers`), `🗑️generated/au/health-<origin>.json` (`--section=health`), `🗑️generated/au/full-g1-m07.json` (`--json --origin=g1-m07`).

## Field sources

- liveness, recorded, stage, stageIndex/stageCount, attempts: JSON `sections.workers.rows[].liveness|recorded|stage|stageIndex|stageCount|attempts`, same values in the text row `  <origin> <platform>: ...` of the `Workers:` block.
- failed count: JSON `rows[].recent.failed` (last 12 h, `recent.hours` = 12). Stalled and timedOut from `recent.stalled|timedOut`.
- refusal: JSON `rows[].refusal.code` and `refusal.en`.
- disk free: JSON `rows[].disk.freeBytes` (shown here in GiB) with `disk.ageSeconds`. Text: `disk X GiB of Y GiB free` in the worker row.
- swap and memory level: JSON `rows[].memory.swapUsedMegabytes` and `memory.level`.
- collection refusal: JSON `rows[].collect.state`.
- replica backlog: text Findings line `[warning] replica <origin> is N events behind (bound 2000)`.
- liveness alerts: text Findings line `[alert] worker <origin> showed no sign of life for N h`.
- fleet-wide health board: JSON `sections.health.rows[].firstError.message` and `sections.health.counts`.

Per-worker first error text is NOT exposed by `repo fleet status` for any worker. The only per-worker texts available are the refusal text (m18), the Findings lines, and the stage text of m10. The health firstError is a fleet-wide board, identical in every origin's file, so it is not attributed to any single worker here.

## Per-worker table (19 workers; the server has no worker row)

Captures were taken a few minutes apart, so memory values may show a later state than the text rows.

| Origin | OS | Liveness | Stage (idx/5) | Attempts | Failed 12h | Refusal | Disk free GiB (age s) | Swap MB | Mem level | Groups |
|---|---|---|---|---|---|---|---|---|---|---|
| g1-m01 | macos | offline | ready, repo-mcp 2/5 | 29 | - | - | 8.43 (87809, stale) | 2301 | calm | G4, G2 |
| g1-m02 | macos | working | running, repo-mcp 2/5 | 67 | - | - | 21.79 (507) | 12533 | danger | G3, G2, G5 |
| g1-m03 | macos | silent | running, repo-mcp 2/5 | 43 | 3 | - | 15.76 (38381, stale) | 4799 | calm | G3, G2, G6 |
| g1-m04 | linux | offline | running, repo-mcp 2/5 | 13 | - | - | 137.88 (112952, stale) | 8203 | calm | G4 |
| g1-m05 | windows | silent | running, native 1/5 | 37 | 0 (stalled 1, timedOut 1) | - | 106.76 (520) | n/a | calm | G6 |
| g1-m06 | macos | ready | ready, workspace 5/5 | 34 | 5 | - | 14.81 (547) | 2781 | guard | G7, G2, G5 |
| g1-m07 | macos | working | running, repo-mcp 2/5 | 64 | 24 | - | 16.69 (323) | 1126 | calm | G3, G2 |
| g1-m08 | macos | working | running, workspace 5/5 | 7 | 7 | - | 13.58 (644) | 1273 | calm | G7, G2 |
| g1-m09 | - | absent | no record | 0 | - | - | - | - | - | G8 |
| g1-m10 | macos | working | running, repo-mcp 2/5 | 69 | 14 (stalled 1) | - | 21.34 (234) | 957 | calm | G3, G2 |
| g1-m11 | macos | silent | running, repo-mcp 2/5 | 175 | 13 (stalled 1) | - | 11.63 (1684) | 2058 | calm | G3, G2, G6 |
| g1-m12 | macos | ready | ready, repo-mcp 2/5 | 4 | 8 (stalled 2, ok 1) | - | 22.63 (202) | 1763 | calm | G3, G2 |
| g1-m13 | macos | offline | ready, workspace 5/5 | 0 | - | - | 27.0 (374895, stale) | 2200 | danger (stale) | G4 |
| g1-m14 | macos | silent | ready, workspace 5/5 | 2 | 2 | - | 24.08 (5962) | 1217 | calm | G6, G7 |
| g1-m15 | macos | working | running, repo-mcp 2/5 | 58 | 12 | - | 23.75 (177) | 1241 | calm | G3, G2 |
| g1-m16 | macos | working | running, workspace 5/5 | 7 | 7 | - | 25.59 (94) | 3858 | calm | G7 |
| g1-m17 | macos | ready | ready, workspace 5/5 | 0 | - | - | 13.87 (419) | 2269 | calm | G2 |
| g1-m18 | macos | working | waiting, repo-mcp 2/5 | 0 | 3 (ok 1) | memory-low | 25.54 (940) | 1268 | calm | G5 |
| g1-m19 | macos | offline | running, repo-mcp 2/5 | 14 | - | - | 83.34 (111155, stale) | 1044 | calm | G4 |
| g1-server | - | no worker row | host | - | - | - | host free 110.3 GiB | host swap 4107 | host load 54 | host only |

Sources per column: liveness, stage, attempts, refusal, disk, swap and memory level from `workers-<origin>.json`; failed from `recent.failed`. Server values from `status-g1-server.txt` lines `Memory: ... swap 4107 MB, load 54` and `Storage: host free 110.3 GiB`.

Group key: G1 replica behind, G2 disk below 24 GiB, G3 repo-mcp retry loop, G4 offline, G5 memory hold or refusal, G6 silent or stale beat, G7 workspace stage failures, G8 no record.

## Ranked groups (by workers affected)

Groups overlap because a worker can have several blockers. Counts are per group.

### G1. Replica behind the 2000-event bound (17 workers)
Exact text: `[warning] replica <origin> is N events behind (bound 2000); the busiest source of the events it still has to read is vcs with N percent` (text Findings, `repo fleet status --origin=<id>`).
Workers with that Findings line: m01 1421164, m02 1010828, m03 1071147, m04 1433787, m05 1133117, m06 1458351, m07 617982, m08 990767, m11 701400, m12 321914, m13 1807173, m14 1130642, m15 330434, m17 1459258, m18 102288, m19 1436970 (16 workers). m10 has no Findings line, but its stage text says `The replica of this machine still has 26242 fleet events to apply, so the checkout is incomplete; stage repo-mcp waits until the replica has caught up.` (text row, `status-g1-m10.txt`), which makes it a direct stage blocker.
Root: the replica does not catch up; the busiest source is vcs at 60 to 84 percent.

### G2. Disk below the 24 GiB floor (11 workers)
Exact text where stated: `[warning] worker <origin> has N GiB of 228.27 GiB free on its disk, below 24 GiB` (Findings, cited for m02, m06, m07). JSON `disk.freeBytes` is below 24 GiB for m01 8.43, m02 21.79, m03 15.76, m06 14.81, m07 16.69, m08 13.58, m10 21.34, m11 11.63, m12 22.63, m15 23.75, m17 13.87.
Caveat: the m01 and m03 disk readings are 24 h and 10.6 h old (`disk.ageSeconds` 87809 and 38381), and the text row says "not judged", so they are not current evidence.
Largest consumer is the image cache `r`: 97.1 GiB (m02), 81.26 GiB (m06), 99.46 GiB (m07), from the Findings lines.

### G3. repo-mcp stage retry loop with failed runs (7 workers)
Workers: m02 (attempts 67), m03 (43, failed 3), m07 (64, failed 24), m10 (69, failed 14, stalled 1), m11 (175, failed 13, stalled 1), m12 (4, failed 8, stalled 2), m15 (58, failed 12).
Exact per-worker error text: NOT available from `repo fleet status` for any of these workers. The brief's premise that they loop on one shared root error is therefore not confirmed by per-worker data. The fleet-wide health board's first error is `error: Cannot find module './📦️metadata/🟨️.mjs' from '/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs' … Bun v1.4.2 (macOS arm64)` (`--section=health`, `rows[0].firstError.message`), identical in every origin's file. Whether it is the per-worker cause is unverified.

### G4. Offline, no sign of life (4 workers)
Workers: m01, m04, m13, m19.
Exact text: `[alert] worker <origin> showed no sign of life for N h (last record: ...)`: m01 24.3 h, m04 31.0 h, m13 104.0 h, m19 30.8 h (text Findings). The m13 alert adds: `its warden last reported memory level danger or a hold, so the machine was starved or restarted`.
Root: physical (machine off, asleep, logged out or restarted). Per the brief these are skipped.

### G5. Memory hold or refusal (3 workers)
- m18: JSON `refusal.code` = `memory-low`, `refusal.en` = `Free memory below the floor plus the measured peak of the stage for stage repo-mcp (7414 MB available, 7667 MB floor); waiting.` Liveness working, stage waiting, attempts 0. The text row of the earlier capture showed 7150 MB available.
- m02: JSON `memory.level` danger, `swapUsedMegabytes` 12533, `availableMegabytes` 2850.
- m06: JSON `memory.level` guard, `availableMegabytes` 6755, `swapUsedMegabytes` 2781. Its earlier text Findings line read `[alert] worker g1-m06 is at memory level danger: 3171 MB available (guard 1638 MB, danger 819 MB), swap 1502 MB, pressure warn`.
- Host (g1-server): `Fleet of machines` line `refusals by cause: load 1, memory 22, queue-order 3` (`status-g1-server.txt`, JSON not checked for this line).

### G6. Silent or stale readiness beat (4 workers)
Workers: m03 (record 38311 s old), m05 (record 154 s, JSON `liveness` silent), m11 (record 1400 s), m14 (record 5763 s). Text row wording: `stale readiness beat` (m03, m11, m14).
m05 is `silent` in JSON but `working` in the text capture a minute earlier, so treat it as flapping.

### G7. Workspace stage with failed runs (4 workers)
Workers: m06 (failed 5, ready, guard level), m08 (failed 7), m14 (failed 2, silent), m16 (failed 7).
Exact per-worker text: not exposed (same limitation as G3). m17 is also at workspace but has 0 attempts and 0 failed, so it is not counted here.

### G8. No record (1 worker)
m09: text row `g1-m09 -: no record, stage - (0/0), attempt 0, record -, machine -; memory -, host name unknown (nothing published yet)` (`status-g1-m09.txt`). JSON `liveness` = absent (`workers-g1-m09.json`).

## Board-level facts (not per worker)

- Health board (`--section=health`, counts): broken 3806, blocked 144, ok 781 over 4731 crate checks, at revision OPS1c-20261208T120747-79edd9; `complete: false`.
- Sealed implementation (`--json --origin=g1-m07`, `sections.sealed.entries[3].blocked.first`): 1 blocked entry, `📨️playground-request/🟦️.ts:0:0 SyntaxError: Export named 'rootDevPlaygroundPreparedChildV1' not found in module 'semio-source:...'`. Possibly relevant to the repo-mcp stage; not verified.
- Collection refused by workers (JSON `collect.state` = refused): m02, m05, m06, m08, m12, m17.
- Remote cache: `Remote cache requests refused: 20429` in the last 15 min on m02 (text Counters line, `status-g1-m02.txt`).
- Offload: `declined: local-slot 36857, cheap 21185, unmapped-path 3566, infrastructure 2621 ...` (text Offload line, `status-g1-m02.txt`).

## Ranking summary

| Rank | Group | Workers | Source |
|---|---|---|---|
| 1 | G1 replica behind bound 2000 | 17 | text Findings; m10 stage text |
| 2 | G2 disk below 24 GiB | 11 | JSON `disk.freeBytes` (m01, m03 stale) |
| 3 | G3 repo-mcp retry loop, failed runs | 7 | JSON `attempts`, `recent.failed`; error text not exposed |
| 4 | G4 offline, no sign of life | 4 | text Findings alert |
| 4 | G6 silent or stale readiness beat | 4 | JSON `liveness`; text "stale readiness beat" |
| 6 | G7 workspace stage with failed runs | 4 | JSON `stage`, `recent.failed` |
| 7 | G5 memory hold or refusal | 3 | JSON `refusal.code`, `memory.level` |
| 8 | G8 no record | 1 | text row m09 |
