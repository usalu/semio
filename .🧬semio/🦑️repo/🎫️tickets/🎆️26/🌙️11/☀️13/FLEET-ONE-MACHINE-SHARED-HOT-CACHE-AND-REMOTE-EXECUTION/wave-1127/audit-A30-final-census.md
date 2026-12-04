# 🧾 Audit A30 Final Census (Wave 1201)

Read-only snapshot taken 2026-12-02 22:17 CET. Sources: `S/origins/<o>/ready.json`, `repo fleet status --json`, `T/🗑️generated/H403/train.log`, `T/🧰️scripts/H403/queue.txt`. Nothing edited or killed.

## 1. Origins: Ready, stuck stage, heartbeat

Ready count: **8 of 16** (A29: 5/16, so +3). Heartbeat age is the `ready.json` update age (`fleet status` recordAgeSeconds agrees within a few seconds).

| Origin | Ready | State / stage | Stuck or notable | Heartbeat |
|---|---|---|---|---|
| g1-server | no | no `ready.json`; `attest.json` fresh | no worker record, not in fleet worker rows | attest 0 s |
| g1-m01 | yes | ready, refreshing workspace | warden cancelled 6 ops in 15 min | 4 s |
| g1-m02 | no | running, workspace (attempt 2) | adopted; graph slice read long (3999 s); tree diverged | 0 s |
| g1-m03 | yes | ready, refreshing workspace | tree diverged; warden cancelled ops | 4 s |
| g1-m04 | no | running, workspace (attempt 44) | "still working after 3269 s" in door.script | 8 s |
| g1-m05 | no | backoff, **tools** stage (attempt 161) | stage-failed, exit 1, retrying; disk low 23 GiB | 21 s |
| g1-m06 | yes | ready, refreshing workspace | none | 5 s |
| g1-m07 | yes | ready, refreshing workspace | warden cancelled ops | 3 s |
| g1-m08 | no | running, workspace (attempt 30) | waiting on host capacity decision (5517 MB) | 6 s |
| g1-m09 | no | **absent** (only `fleet-auth.json`, Nov 14) | open since A27, unchanged | n/a |
| g1-m10 | yes | ready, refreshing workspace | not-portable declines | 3 s |
| g1-m11 | no | running, workspace (attempt 64) | tree lagging; graph slice 709 s | 2 s |
| g1-m12 | no | running, workspace (attempt 12) | waiting on host capacity decision | 4 s |
| g1-m13 | yes | ready, **refusal source-transient** | workspace failed on checkout source, exit 1, retries after tree change | 2 s |
| g1-m14 | yes | ready, refreshing workspace | tree diverged; not-portable declines | 16 s |
| g1-m15 | no | running, workspace (attempt 22) | "still working after 4406 s" in source.served | 6 s |
| g1-m16 | yes | ready, refreshing workspace | exec.refused and queue-timeout in last hour | 4 s |

Fleet summary at 22:16: running 10, blocked 1, waiting 2, alerts 4, warnings 25. Capacity: 16 grants, 2 waiters, spare -9074 MB under floor.

## 2. END lines in train.log since 20:00 (last one 21:43:11)

Eleven END lines. Two landed, eight refused, one with no reason logged.

| Time | ID | Result |
|---|---|---|
| 20:10:53 | H468f | refused (1 gate) |
| 20:13:47 | H465 | rc=2, no reason logged |
| 20:49:13 | H448a2 | refused (2 gates) |
| 20:54:14 | H467 | refused (1 gate) |
| 21:03:02 | H445A0b | refused (1 gate) |
| 21:08:44 | H445A0b | refused (1 gate) |
| 21:29:11 | H440d | refused (1 gate) |
| 21:30:51 | H465b | **landed** 5 files (remote-cache, remote-execution) |
| 21:41:57 | H458e | **landed** 8 files (graph) |
| 21:41:58 | H464 | refused (6 problems) |
| 21:43:11 | H448a3 | refused (2 gates) |

## 3. Current queue (T/🧰️scripts/H403/queue.txt, 21 entries)

Format is `id worktree [deps]`. Worktrees live under `/Users/ueli/semio-wave-sp/1201/`.

H481a, H467b (dep H482/H467), H448a4, H445A0c (dep H481a), H464b, H444b (dep H440d), H445A1b (dep H445A0c), H445B (dep H445A0c, H445A1b), H447 (dep H445B), H461 (dep H447), H478 (dep H461), H476 (dep H464b), H469 (dep H448a4), H388f3, H388f4, H388f5, H479, H480, H468g, H419q, H413c.

Note: H445A0b was refused twice in this window, and H440d and H464 are refused too; queue entries that depend on them (H444b, H476, H445A0c chain) are blocked by those refusals.

## 4. Top 5 live refusal or decline classes, last 60 min

Source is the 3600 s rate window in `fleet status`, plus the current `ready.json` refusals. Test-pollution strings were excluded and none appeared. Counts are decisions, not all failures.

1. `cache.skip.upload-entry-gone`: 2986 (g1-m01 only). Cache upload skipped because the entry vanished.
2. `exec.decline.cheap`: 474 (fleet). Work kept local because it is cheap; a policy decision, not a fault.
3. `exec.decline.local-slot`: 448 (fleet). No local slot; declined to local.
4. `exec.decline.infrastructure` / `exec.offload.fellback`: 161 each (fleet; m01 43, m03 14, m10 4, g1-server 12).
5. `exec.decline.not-portable`: 91 (fleet; m01 34, m16 25, m14 8, m10 5, g1-server 12, others).

Also live but smaller: `warden.cancelled` 30 (m03 21, m07 7, m16 2), `exec.refused` 9 (m16 8, m14 1), `queue-timeout` 9. Current ready-record refusals: m05 `stage-failed`, m13 `source-transient`.
