# Read-only audit: lost folder, emergency clean-up, memory guard (2026-12-30)

All times are UTC. Nothing was changed, started, restarted or removed. Scratch output is in `/private/tmp/claude-501/s/988165148325/scratchpad` (outside the repo).

Deviation to note: on the six unsent-work machines (g1-m02, m06, m11, m17, m20, m22) I used the read-only verb `lost` (op `entries` and `list`) instead of the verbs you listed (`listing`, `read`, `status`, `log`, `ping`). `lost` is the gate's own read-only verb for `.cache/f/lost`, because `listing` refuses `.cache`. It writes nothing. Two workers (g1-m03, g1-m14) returned an error for `entries`; each was asked once.

Q2 (proof for emergency removal) was skipped as instructed.

## 1. g1-m20: has `collect` run, when, what was removed

Measured (`log` verb, `collect.jsonl` tail of g1-m20; store file `collect-last.json`):

| When (UTC) | Source | What happened to `.cache/f/lost` | Other effect |
|---|---|---|---|
| 01:35:00 | emergency reclaim, `collect.jsonl` | removed 0 entries older than 2 days, kept 1112 | rust partition: 40 MB removed |
| 02:35:30 | emergency reclaim | removed 0, kept 1113 | rust: 1.1 GiB removed; build image `o` retired |
| 03:37:40 | emergency reclaim | removed 0, kept 1116 | rust: 9 MB removed; build image `o` retired |
| 04:39:17 | emergency reclaim | removed 0, kept 1116 | rust: 8 KB removed |
| 04:41:32 | dry run from g1-server (`collect-last.json`, store) | not in scope (dry run, partitions only) | nothing removed |

- Inferred: the four emergency reclaims were triggered by free space below the 24 GiB floor; the mesh logs no requester for them. I could not tell whether they were hand-sent or healer-sent.
- Healer audit rows (`collect-disk`, peer g1-m20): not found in the hub's top-level `.json` and `.jsonl` files or in `host-log`. Not in the store beyond `collect-last.json`. "No evidence found" for the healer rows.
- The `collect.jsonl` file is 1.9 MB; only its tail was read, so earlier history is not covered.

## 2. Replica `lost` folder per worker (Q1)

Measured: `entries` = non-round children (older, not `<ms>-<digest>` rounds); `rounds` = rounds that the replica set aside (`set-aside`); the first page is the oldest by round name (200 per page; `more` = further pages exist).

| Worker | Entries | Oldest entry (UTC) | Rounds, first page | Oldest round event (UTC) | Removal evidence |
|---|---|---|---|---|---|
| g1-m01 | 11 | 2026-12-11 02:50 | 200, more | 2026-12-10 15:28 | not read |
| g1-m02 | 13 | 2026-12-05 19:10 | 200, more | 2026-12-11 03:31 | not read |
| g1-m03 | could not be read | - | 200, more | 2026-11-13 07:02 | not read |
| g1-m05 | 200+ (paged) | 2026-12-08 13:30 | 200, more | 2026-12-18 01:29 | not read |
| g1-m06 | 200+ (paged) | 2026-12-14 20:51 | 200, more | 2026-11-13 04:15 | not read |
| g1-m07 | 3 | 2026-12-18 18:52 | 200, more | 2026-12-13 16:31 | not read |
| g1-m08 | 2 | 2026-12-15 08:18 | 200, more | 2026-12-22 18:13 | not read |
| g1-m10 | 1 | 2026-12-30 03:24 | 200, more | 2026-12-10 14:44 | not read |
| g1-m11 | 4 | 2026-12-18 18:52 | 200, more | 2026-12-20 01:59 | not read |
| g1-m12 | 151 | 2026-12-17 16:18 | 99, complete | 2026-12-16 02:58 | not read |
| g1-m14 | could not be read | - | 200, more | 2026-12-10 11:50 | not read |
| g1-m15 | 5 | 2026-12-08 00:37 | 200, more | 2026-12-10 10:47 | not read |
| g1-m16 | 6 | 2026-12-04 21:22 | 200, more (1 round without reason) | 2026-12-18 21:33 | not read |
| g1-m17 | 13 | 2026-12-04 02:02 | 200, more | 2026-12-10 15:30 | not read |
| g1-m18 | 9 | 2026-12-04 04:40 | 200, more | 2026-12-11 03:25 | not read |
| g1-m20 | 4 | 2026-12-14 04:44 | 200, more | 2026-12-10 14:44 | see section 1: 0 removed by all four emergency runs |
| g1-m21 | 200+ (paged) | 2026-12-19 09:57 | 200, more | 2026-12-11 03:20 | not read |
| g1-m22 | 3 | 2026-12-19 02:56 | 200, more | 2026-11-13 04:15 | not read |

Not called: g1-m04, m13, m19 (offline or not in roster), g1-m09 (never enrolled), and the hub itself.

Inferred: every listed round is still present, including rounds from 2026-11-13. Old rounds were therefore not removed on these machines, at least in the first page of each listing. A removed round would not show here, so this does not prove that none was removed earlier.

## 3. Memory guard (warden) state per worker (Q3)

Measured: `repo fleet status --section=workers --json`, `atMs` 1798606770186 (04:59:30 UTC). Age = age of the guard's last published state at that time.

| Worker | Worker liveness | Heartbeat age (s) | Guard mode | Guard level | Guard age (s) | Flag |
|---|---|---|---|---|---|---|
| g1-m01 | silent | 411 | enforce | calm | 1127576 | guard stale (worker also silent) |
| g1-m02 | ready | 10 | enforce | calm | 9 | alive |
| g1-m03 | ready | 9 | enforce | danger | 25 | alive |
| g1-m04 | offline | 497175 | enforce | calm | 773392 | stale (offline) |
| g1-m05 | offline | 51401 | observe | calm | 654245 | stale (offline) |
| g1-m06 | ready | 8 | observe | calm | 32 | alive |
| g1-m07 | ready | 9 | enforce | guard | 13 | alive |
| g1-m08 | working | 9 | enforce | calm | 15 | alive |
| g1-m09 | absent | none | none | none | none | no guard |
| g1-m10 | ready | 8 | enforce | danger | 8 | alive |
| g1-m11 | ready | 8 | enforce | calm | 14 | alive |
| g1-m12 | silent | 14 | enforce | calm | 684250 | OLD guard, worker fresh |
| g1-m13 | offline | 384098 | enforce | calm | 540420 | stale (offline) |
| g1-m14 | ready | 10 | enforce | calm | 15 | alive |
| g1-m15 | ready | 18 | enforce | calm | 16 | alive |
| g1-m16 | ready | 7 | enforce | calm | 13 | alive |
| g1-m17 | ready | 12 | enforce | calm | 12 | alive |
| g1-m18 | ready | 13 | enforce | calm | 13 | alive |
| g1-m19 | offline | 1847200 | enforce | calm | 1847207 | stale (offline) |
| g1-m20 | ready | 11 | enforce | calm | 14 | alive |
| g1-m21 | ready | 8 | enforce | guard | 19 | alive |
| g1-m22 | ready | 11 | enforce | calm | 17 | alive |

Inferred: the guard publishes about every 8 to 25 s on the alive workers, so the "every few seconds" is roughly right. Only g1-m12 is a fresh worker with an old guard (684250 s). g1-m05 runs in observe mode and g1-m06 in observe mode. g1-m09 has no guard.

## Could not find out

- Whether the mesh `collect` on g1-m20 was hand-sent or healer-sent (no requester in the rows; no healer `collect-disk` rows found).
- Whether any other worker removed `lost` rounds earlier: only g1-m20's log was read, and only its tail.
- Total round counts per worker: listings were paged at 200 and only the first page was read, except g1-m12.
- Causes of the `entries` errors on g1-m03 and g1-m14 (one attempt each).

## 4. Clean-up sweep of `.cache/f/lost`, `f/recovery`, `f/conflicts`, `f/held-release`, `f/quarantine` (read only, 2026-12-30)

Method: each machine was asked only if its attest was 180 s old or less at the time of the call (all were: 0 to 99 s). Source: mesh verb `log`, the `collect.jsonl` tail (the verb takes no page argument, so no paging backwards was possible; `read` cannot reach the entry directory). Store: `collect-result-*.json` and `collect-last.json` in each origin folder, single files. Times are CET (UTC + 1 h). The runs of `repo cache gc` are not in the mesh log and were not read.

Hits, first:

| Machine | Time (CET) | What | Number | Bytes | Who started it |
|---|---|---|---|---|---|
| g1-m08 | 2026-12-29 15:01:13 (run started 15:01:08, free 2.13 GiB, below the 24 GiB floor) | `replica-leftovers`, path `lost`, state `removed`: "removed 15 entries of .cache/f/lost older than 2 days, kept 1760" | 15 removed | 462 848 | not recorded in the rows; the run is an emergency collect (`collect.jsonl` does not name a requester) |
| g1-m08 | 2026-12-30 03:11:41 to 03:13:02 (store, `collect-result-08d5a44adcfd.json`, requester g1-m08, real run) | text "Machine bound replica-lost: 40.16 MiB freed.", reason `retirement-deferred`, bytes 0 on that row | ambiguous | 40.16 MiB as text, 0 as value | g1-m08 (requester field) |
| g1-m08 | 2026-12-30 04:38:46 (store, `collect-result-4393acfbab7c.json`) | "Machine bound replica-lost: 0 B freed.", `retirement-deferred` | 0 | 0 | g1-m08 |

No `leaked-images` removal and no other `replica-lost` removed-bound row in any readable file. The `leaked-images` rows in the store are all dry runs from g1-server at 05:00 CET (and two dry runs from g1-m22 at 12-29 22:58 CET), with zero bytes. `removed-bound` appears in many store results as a generic state; none of those rows names `replica-lost` or `lost`.

Per machine:

| Machine | Attest at call (s) | Log read (CET, first to last row, rows) | Reaches back to oldest possible loss? | Lost removals in the window | Store results | Verdict |
|---|---|---|---|---|---|---|
| g1-m03 | 0 | 2026-12-30 04:08:40 to 06:14:31 (53) | no; not known before 2026-12-30 04:08 | none (kept 5050 to 5064) | none | no removal in window |
| g1-m07 | 11 | 2026-12-30 03:11:37 to 06:15:46 (75) | no; not known before 2026-12-30 03:11 | none (kept 859) | none | no removal in window |
| g1-m10 | 27 | 2026-12-29 23:10:20 to 2026-12-30 02:26:28 (97) | no; not known before 2026-12-29 23:10 | none (kept 2094 at 01:20:39) | none | no removal in window |
| g1-m15 | 99 | 2026-12-30 04:27:46 to 05:30:32 (107) | no; not known before 2026-12-30 04:27 | none (kept 2633) | none | no removal in window |
| g1-m16 | 32 | 2026-12-30 03:42:32 to 05:57:21 (97) | no; not known before 2026-12-30 03:42 | none (kept 221, 224) | none | no removal in window |
| g1-m18 | 30 | 2026-12-30 05:23:34 to 05:23:52 (112) | no; not known before 2026-12-30 05:23 | none (kept 1887) | none | window of 18 s only |
| g1-m21 | 18 | not readable: `collect.jsonl` missing from the log response | unknown | unknown | none | could not be read |
| g1-m08 | 76 | 2026-12-29 15:01:08 to 2026-12-30 05:36:34 (60) | no; not known before 2026-12-29 15:01 | 15 removed at 12-29 15:01:13, 462 848 bytes (hit) | `replica-lost` text (see hits) | hit |
| g1-m22 | 9 | 2026-12-27 10:01:32 to 2026-12-29 05:07:37 (84) | no; not known before 2026-12-27 10:01 | none in window (no `lost` row) | none | no emergency run in window |
| g1-m11 | 53 | 2026-12-30 02:44:57 to 06:15:58 (92) | no; not known before 2026-12-30 02:44 | none (kept 864, 959) | none | no removal in window |
| g1-m17 | 3 | 2026-12-29 01:53:00 to 14:24:19 (90) | no; not known before 2026-12-29 01:53 | none (kept 1103, 1136) | none | no removal in window |
| g1-m20 | 5 | 2026-12-30 02:34:41 to 06:05:11 (70) | no; not known before 2026-12-30 02:34 (the part before 01:35 UTC is not in the tail) | none (kept 1112 to 1116, four runs) | dry run only | no removal in window |
| g1-m02 | 86 | 2026-12-30 03:05:34 to 05:56:00 (98) | no; not known before 2026-12-30 03:05 | none (kept 4722 to 4867) | none | no removal in window |
| g1-m06 | 7 | 2026-12-30 05:09:09 to 06:14:30 (106) | no; not known before 2026-12-30 05:09 | none in window (no `lost` row) | none | no emergency run in window |

Unknown: the oldest possible loss on these machines reaches back to 2026-11-13 (the oldest round seen in the earlier listings on g1-m03, m06 and m22), and no log window reaches that far. A clean-up before the window start cannot be seen from these logs.

## Judged by the coordinator, 06:32 (corrects "ambiguous" above)

**g1-m08, 30 December, 03:11:41: a real loss.** Read in `collect-result-08d5a44adcfd.json`: requester g1-m08, `dryRun: false`, "Machine bound replica-lost: 40.16 MiB freed." The text "freed" is written only by a real run (`bounds.freed`); a dry run writes "would be freed" (`bounds.dry`). The bytes field of the row is 0 because the class cache-images repeats the line as plain text. Names of the entries: not known.
Other machines with that line in the results still kept: g1-m13 (23 December, 0 B, three times). In all others the line does not occur, which proves nothing: only about 9 results per machine are kept.
