# A27 audit: fleet after H415 (wave 1201)

Snapshots: 03:55 and 04:10 (12/01). H415 landed 03:37 (coordination.md line 1191). Sources: `repo fleet status --json` (scratchpad fleet-0355.json, fleet-0410.json), per origin `S/origins/<o>/attest.json` (`code`, mtime as heartbeat), `ready.json`, `refused.json`, `converge.json`.

## Verdict

- **Adopted new code:** 15 of 17 origins run code `8c779803` (g1-server plus g1-m01 to m04, m06 to m08, m10 to m16). Not adopted: g1-m05 (still `b4c5ec07`, offline). g1-m09 has no store record at all.
- **Ready:** 6 of 16 worker origins at 04:10 (g1-m01, m04, m06, m10, m11, m13). g1-server has no `ready.json`. A25 had 7/16 at 01:20, so the delta is **-1**, and the count was already 6 at 03:55.
- **Self-check refusals stopped:** the only self-check refusals in the last 60 min are from 03:00 to 03:18, before H415 landed. None after 03:37. The class is closed by H415; the 04:10 census still counts one g1-server entry (03:18:36) as stale.
- **Not yet moving:** the workers are adopting code but not converging to Ready. Seven origins (m02, m03, m07, m08, m14, m15, m16) sit in `workspace`/`dependencies` with long graph-slice reads (734 to 797 s) and capacity waits (m08: 8805 s waiting for run-many). Lanes H409, H414, H416, H418, H420, H422 are not landed yet.
- **Converge:** `converge.json` now exists on 15 origins, status `converged` except m04 (blocked, code-adopting, at 03:55; converged at 04:10) and m13 (waiting, at 04:10). Its `code-refused` at 03:55 was transient. Nothing reports diverged trees now except m07 `stale` and m05 `stale`.

## OPEN-NO-LANE blockers (ranked by impact)

1. **g1-m05 offline, stuck in stage `tools`.** Heartbeat 1026 s at 04:10; ready-log `[repository:command] still running after 4964 s`; its code `b4c5ec07` is old and it is not adopting. The fleet finding says check power and network. No lane covers an offline origin.
2. **g1-m09 absent.** No `attest.json`, `ready.json` or `refused.json`; the fleet status lists it as absent. Unknown cause, no lane.
3. **Host-name duplicate on 6 machines** (g1-m03, m06, m13, m14, m15, m16 all carry `uelis-mac-mini-2`). Needs the operator command `repo fleet hostname apply` on each machine. No lane.
4. **Warden overhead and interventions** on 6 to 7 workers (`worker-warden-overhead`, `worker-warden-intervened`: m02, m04, m06, m07, m08, m11, m12). The warden takes 39 to 43 percent of a core on m02. No lane.

## Blockers mapped to lanes (for reference)

| Live class (last 60 min) | Origins | Count | Lane / status |
|---|---|---|---|
| `Internal error: Complete qualified current dependency links required (reference b5f38185)`, stage `dependencies` stage-failed | m02 (att 169), m12 (att 67) | 2 | H409, READY 02:2x, not landed |
| `[capacity] waiting 8805s for run-many` (memory grant) | m08 | 1 | H416, H418, H420, H422 (none landed) |
| `Reading the project graph slice` 734 to 797 s, workspace stage | m07, m16 (+ m03, m14, m15 slow) | 5 | H416, H422 (not landed) |
| Disk low (m08 18.7 GiB free, m13, m14) / cache over budget by 171 GiB | m08, m13, m14 | 3 | H414 (not landed) |
| Swap high (m01 13 GB swap, m02, m04, m14, m16) | 5 | 5 | H418, H420 (not landed) |
| self-check `exited with 0` refusal (pre-H415, 03:00 to 03:18) | g1-m01, m02, m03, m04, m06, m08, m10, m12, m16, g1-server | 13 (last one 03:18:36) | H415, landed 03:37; stale |
| `the daemon was not ready after 900 s` (transient) | g1-m05 | 1 (03:18:57) | pre-H415, stale |

Excluded as test pollution: `boom`, `secret implementation detail`, `different`, `ts.preProcessFile is not a function`.

## Per-origin table (04:10)

Source columns: `code` = attest.json code prefix; `hb` = attest.json age in s; `ready`, `state`, `stage`, `att`, `refusal` = ready.json; `converge` = converge.json status; `fleet` = `repo fleet status` liveness and tree.

| origin | code | hb s | ready | state / stage | att | refusal | converge | fleet liveness / tree |
|---|---|---|---|---|---|---|---|---|
| g1-server | 8c779803 | 2 | n/a (no ready.json) | n/a | n/a | n/a | converged | n/a |
| g1-m01 | 8c779803 | 4 | yes | ready | 0 | none | converged | ready / ok |
| g1-m02 | 8c779803 | 6 | no | running / dependencies | 169 | stage-failed (dep links) | converged | working / ok |
| g1-m03 | 8c779803 | 3 | no | running / workspace | 9 | none | converged | working / ok |
| g1-m04 | 8c779803 | 1 | yes | ready | 0 | none | converged | ready / ok |
| g1-m05 | b4c5ec07 | 1026 | no | running / tools | 0 | none | none | offline / stale |
| g1-m06 | 8c779803 | 2 | yes | ready | 0 | none | converged | ready (no fleet row) |
| g1-m07 | 8c779803 | 129 | no | running / workspace | 21 | none | converged | working / stale |
| g1-m08 | 8c779803 | 3 | no | running / workspace | 5 | none | converged | working / ok |
| g1-m09 | none | n/a | n/a | n/a | n/a | n/a | none | absent |
| g1-m10 | 8c779803 | 6 | yes | ready | 0 | none | converged | ready (no fleet row) |
| g1-m11 | 8c779803 | 6 | yes | ready | 0 | none | converged | ready (no fleet row) |
| g1-m12 | 8c779803 | 3 | no | backoff / dependencies | 67 | stage-failed (dep links) | converged | working / ok |
| g1-m13 | 8c779803 | 3 | yes | ready | 0 | none | waiting | ready / ok |
| g1-m14 | 8c779803 | 24 | no | running / workspace | 2 | none | converged | working / ok |
| g1-m15 | 8c779803 | 3 | no | running / workspace | 0 | none | converged | working / ok |
| g1-m16 | 8c779803 | 7 | no | running / workspace | 24 | none | converged | working / ok |

Ready delta: 7/16 (A25, 01:20) to 6/16 (04:10), with 15 of 17 origins adopted.
