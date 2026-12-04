# Audit AU4: H403 queue dependency audit

Read-only audit of `🧰️scripts/H403/queue.txt` (86 lines) against `🗑️generated/H403/train.log` (1199 lines). No files were changed except this report.

## Dead dependencies

| line | id | dead dep | likely successor |
|---|---|---|---|
| 21 | H469 | H448a5 | none. H448a5 was refused (`END H448a5 rc=1`, 05:27:39, 2 gates) and no Xb/Xc id is queued or landed |
| 23 | L11c | H479b | none. H479b was refused (`END H479b rc=1`, 07:28:57, 3 gates) and no Xb/Xc id is queued or landed |
| 26 | N6 | N5 | none. N5 is absent from both the queue and the log |
| 33 | G1 | N2 | none. N2 is absent from both the queue and the log |
| 37 | N9b | N9 | N9b itself is queued, but it depends on N9, so it is blocked too. N9 is absent from the log |
| 46 | A1 | N2 | none (same as line 33) |

Six dead-dep rows, five distinct dead ids.

## Dependency classes

- Landed: 54 ids (END/DONE with `rc=0` and text starting `Landed`).
- Queued: all other deps that are queue IDs.
- In flight: none of the queue deps. The two open START lines (`B042503`, `B045823`) are batch runners, not queue ids.
- Dead: H448a5, H479b, N5, N2, N9.

## Transitive blocking

Lines that can never start because of a dead dep, directly or through another blocked line: A1, A1R, G1, H469, L11c, N6, N9b, R8 (8 lines). A1R waits on A1 (line 68). R8 waits on G1 (line 49).

## Other checks

- Dependency cycles: none. No self-loops.
- Duplicate IDs: none.
- STAGE_PATH problems: none. All 86 paths exist and contain `stage.json`.
- stage.json titles over 200 chars:
  - line 3, BC1: 245 chars
  - line 77, TT1: 214 chars
  - line 81, C1c: 361 chars
- Log anomaly: H408 (02:57:18) and H457 (17:09:24) have `rc=0` but text does not say `Landed`, so they count as not landed. Neither is a queue dep, so no classification changes.
