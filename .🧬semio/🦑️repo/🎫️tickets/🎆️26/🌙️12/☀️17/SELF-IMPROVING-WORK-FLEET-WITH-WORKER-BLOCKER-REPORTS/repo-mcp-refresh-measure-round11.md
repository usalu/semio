# repo-mcp readiness refresh: measurement, round 11

Window: 2026-12-20 00:00 to 2026-12-21 02:58 local time (Europe/Zurich, UTC+1 on both days). Snapshot taken 12-21 02:58:15. 2026-12-21 is a partial day (2 h 58 min). Read-only measurement; nothing was changed.

## Headline

- 224 repo-mcp stage runs on 11 workers that had reached Ready before (counted below as refreshes), plus 10 runs on workers that never reached Ready (not counted).
- Per day: 2026-12-20 had 214 runs, 2026-12-21 so far 10.
- Total time spent: 61.9 worker-hours (54.8 h on 12-20, 7.1 h on 12-21). This includes runs still going at the snapshot, counted up to the snapshot only.
- Completed-run duration: median 6m15s, maximum 2h40m (n=217). Successful runs: median 43s (n=64). Failed runs: median 9m03s (n=130). Stalled-and-stopped runs: median 10m39s (n=22).
- Outcomes of the 224: stage-failed 130, ok 64, stalled 22, running at snapshot 5, interrupted 1, failed 1, running when last seen 1.
- Longest runs: g1-m07 3h23m (still running); g1-m13 2h40m; g1-m14 1h54m; g1-m03 1h53m; g1-m17 1h36m.
- Overlap: at most 11 workers refreshed at the same time on 12-20 and 5 on 12-21 so far.
- Memory: highest completed-run peak 5180 MB (g1-m03); 0 completed runs peaked at 8192 MB or more (half of a 16 GB machine). Runs in progress show peaks up to 10662 MB (g1-m07).

## How the runs were found, and what that covers

- `ready-timings.json` per worker keeps the last 40 stage runs of all stages, with start, end, outcome, exit, peak MB and the stage input digest. This is the main source. For most workers the oldest kept run is before 2026-12-20 00:00, so the start of the window is covered. Exceptions where the oldest kept run is inside the window, so earlier runs may have been dropped: g1-m16 (oldest 12-20 01:32), g1-m04 (14:37), g1-m06 (12:24), g1-m21 (02:15). g1-m01, g1-m05 and g1-m19 have no timings or logs inside the window at all (last files 12-17, 12-18 and 12-08), and g1-m08 and g1-m18 show no repo-mcp run in their kept runs.
- The ready logs (`ready-log-repo-mcp*.txt`) hold only the latest run of each kind (normal, failed, stalled), and only the last ~200 lines of it. They do not hold history. I used them for runs newer than the timings file and for in-flight runs.
- `ready.json` is only the current state. Its `startedMs` is not the stage start (for g1-m14 it is 40 min after the run id in the log), so I did not use it for start times. Its `lastFailure` gave one run end with no start (g1-m14 12-21 00:41:20; g1-m20 12-21 00:43:25).
- Timings files are stale for some workers: g1-m02 last updated 12-20 21:26 (then a run started 12-21 ~01:33 that is not in the file), g1-m03 12-20 13:18, g1-m10 16:41, g1-m12 18:20, g1-m13 23:34, g1-m14 17:34, g1-m15 22:44, g1-m17 16:00, g1-m20 19:24. Whether those workers ran nothing since or just stopped writing the file cannot be told from the file.
- A run counts as a refresh when the worker's `ready.json` has a non-null `readyMs` (it had completed readiness once). History of 'was Ready at that moment' is not stored, so some of these runs may have run while the worker was not Ready. Workers with `readyMs` null (g1-m05, g1-m19, g1-m20, g1-m21, g1-m22) are listed separately and not counted.
- Start times of runs still going at the snapshot are estimates from log counters: g1-m02 from `repository:command still running after 5072 s`, g1-m07 from 12152 s, g1-m11 from the artifact build counter (1890 s; the stage began earlier, so this is a lower bound), g1-m12 and g1-m14 from the run id in the log. g1-m15's last status update was 00:59:13 and nothing since, so its run is cut there.
- Two pairs of records share a start time with different ends (g1-m12 12-20 05:22:09, g1-m20 12-20 04:35:37); I kept one record of each.
- g1-m09 and g1-server have no ready files. g1-m21 has timings but no repo-mcp run in them.

## Fleet summary

### Runs per worker per day (refreshes only) and worker-hours

| worker | runs 12-20 | runs 12-21 | hours 12-20 | hours 12-21 | median duration | max duration | peak MB (completed) |
|---|---|---|---|---|---|---|---|
| g1-m02 | 12 | 1 | 4.12 | 1.42 | 5m45s | 1h22m | 3804 |
| g1-m03 | 21 | 0 | 4.10 | 0.00 | 49s | 1h53m | 5180 |
| g1-m07 | 34 | 0 | 8.86 | 2.97 | 10m12s | 1h08m | 3717 |
| g1-m10 | 22 | 0 | 4.97 | 0.00 | 4m10s | 1h11m | 3593 |
| g1-m11 | 22 | 2 | 3.74 | 0.70 | 2m24s | 1h00m | 4022 |
| g1-m12 | 17 | 1 | 3.12 | 0.15 | 3m29s | 1h13m | 2506 |
| g1-m13 | 18 | 0 | 7.98 | 0.00 | 6m13s | 2h40m | 3558 |
| g1-m14 | 20 | 2 | 4.07 | 0.79 | 1m53s | 1h54m | 4697 |
| g1-m15 | 6 | 1 | 2.65 | 0.10 | 5m40s | 1h20m | 4188 |
| g1-m16 | 28 | 3 | 7.45 | 1.00 | 10m28s | 1h05m | 4540 |
| g1-m17 | 14 | 0 | 3.69 | 0.00 | 1m04s | 1h36m | 4584 |
| fleet | 214 | 10 | 54.8 | 7.1 | 6m15s | 2h40m | 5180 |

### Workers refreshing at the same time

| day | maximum at once | first time it was reached | mean at once | hours with 1+ | hours with 3+ | hours with 5+ | hours with 8+ |
|---|---|---|---|---|---|---|---|
| 2026-12-20 | 11 | 12-20 05:24:56 | 2.28 | 17.21 of 24.0 | 7.51 | 4.39 | 1.45 |
| 2026-12-21 (to 02:58) | 5 | 12-21 02:49:08 | 2.40 | 2.97 of 3.0 | 1.26 | 0.15 | 0.00 |

Highest overlap in each hour (counts of eligible workers with a refresh running at some minute of that hour):

| hour starting | max at once |
|---|---|
| 12-20 00:00 | 4 |
| 12-20 01:00 | 4 |
| 12-20 02:00 | 7 |
| 12-20 03:00 | 7 |
| 12-20 04:00 | 10 |
| 12-20 05:00 | 11 |
| 12-20 06:00 | 11 |
| 12-20 07:00 | 5 |
| 12-20 08:00 | 5 |
| 12-20 09:00 | 6 |
| 12-20 10:00 | 4 |
| 12-20 11:00 | 2 |
| 12-20 12:00 | 1 |
| 12-20 13:00 | 2 |
| 12-20 14:00 | 2 |
| 12-20 15:00 | 3 |
| 12-20 16:00 | 2 |
| 12-20 17:00 | 3 |
| 12-20 18:00 | 2 |
| 12-20 19:00 | 2 |
| 12-20 20:00 | 1 |
| 12-20 21:00 | 2 |
| 12-20 22:00 | 4 |
| 12-20 23:00 | 4 |
| 12-21 00:00 | 2 |
| 12-21 01:00 | 4 |
| 12-21 02:00 | 5 |

Only runs with a known start are in the overlap numbers. g1-m14's 00:41 failed run (no start) is not in them. The fleet has 21 workers with a ready file (g1-m01 to g1-m22 without g1-m09).

## What triggered the runs

What the stage definition says (read-only look at the readiness schema and `sidecar/🚦️ready/🟦️.ts`): the `repo-mcp` stage runs `repo run repo-mcp:install` and takes the native source files as its inputs (`nativeSourceInputs`). That set is: `.rs` files, `Cargo.toml`, `Cargo.lock`, `build.rs`, files named `🔣️.json`, `.json` files inside `🧬️schema` and `📖️texts` folders, files pulled in by `include_str!`/`include_bytes!`, and the root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`. Roots: `🧰️framework/🔨️modules` and `🧰️framework/🛍️products/🦑️repo`. TypeScript files (`🟦️.ts`) are not in that set. So by the definition, a TypeScript-only change does not change this stage's input digest. Rust and `🔣️.json` changes do.
I did not resolve `include_str!` targets in the journal check, so my input list can miss a few files.

What the replica journals show (all origins' segments, deduplicated, only events that changed a file's content): in the window there were 13232 content changes to input-set files ([('json', 6297), ('rs', 6046), ('toml', 820), ('lock', 69)]) and 20174 content changes to `.ts` files. Grouping changes less than 2 min apart gives 177 bursts of input-set changes (160 on 12-20, 17 on 12-21), about one every 9 min on average.

How runs line up with those changes:

- For 223 runs with a known start, the median time from the latest input-set change (anywhere in the fleet) to the run start was 65 s; 152 started within 2 min of one and 205 within 10 min. A change shortly before a start is consistent with a trigger but does not prove it, because input changes happened roughly every 9 min.
- Stage digest of a run versus the same worker's previous repo-mcp run (timings only, n=206): different in 199, the same in 7. A different digest means the stage inputs differed from the previous run. The same digest means a retry of unchanged inputs (after a failure or stall).
- For consecutive runs on one worker (n=212), 206 had at least one input-set change in the journal between the two starts and 6 had none. The ones with none are retries (or a change not seen in the journals).
- 0 digests occur on more than one worker: the digest differs per machine, so I could not compare input states across workers by digest.
- Of the 6 consecutive pairs with no input-set change between the two starts, 2 had a `.ts` change between them. Those 2 are the only runs where a TypeScript change is a candidate trigger, and the stage digest does not include `.ts` files, so they are more likely retries after a failure. Rust and `🔣️.json` changes alone are frequent enough to explain the run rate. This does not prove that no TypeScript change ever caused a run: other things (the launcher, the environment, the repo binary generation checks such as `code-changed` and `green-heal` waits) are not visible in the journals.
- Most runs failed or stalled and were retried: 130 of the 224 ended `stage-failed` and 22 were stopped by the supervisor as stalled. Only 64 ended `ok`. The data does not say why they failed; the failed logs I read mostly end with `repository:command failed with exit code 1` or exit 75 or 2, and several name a source tree that changed while the install was copying it.

## Peak memory

Sources: `peakMegabytes` per run in `ready-timings.json` (completed runs); `ready.json` `peakMegabytes` (for runs in progress); `[capacity]` lines in the ready logs; `memory.json`. How `peakMegabytes` is measured was not verified. In `ready.json` it is the maximum over attempts kept in the worker state (`Math.max(state.peakMegabytes, result.peakMegabytes)` in the stage runner), so it can come from an earlier attempt than the one now running. `memory.json` is a single snapshot of the warden; it keeps no history of memory use. The `metrics/*.ring` files are binary and I did not decode them.

Runs in progress at the snapshot (all machines have 16384 MB of RAM unless noted):

| worker | state | ready.json peak MB | host available MB | compressed MB | pressure | capacity memory waits in the current log |
|---|---|---|---|---|---|---|
| g1-m02 | ready/refreshing | 6293 | 7025 | 6459 | normal | none |
| g1-m07 | ready/refreshing | 10662 | 7027 | 5127 | normal | none |
| g1-m11 | ready/refreshing | 8209 | 7935 | 3718 | normal | none |
| g1-m12 | running/previous-failed | 6323 | 7126 | 3086 | normal | none |
| g1-m14 | ready/refreshing | 6335 | 7561 | 4152 | normal | 49 lines, longest wait 2345 s |
| g1-m15 | ready/refreshing | 7216 | 6960 | 3847 | normal | 1 lines, longest wait 0 s |
| g1-m20 | running/adopted | 6204 | 7164 | 3503 | normal | none |
| g1-m13 | backoff/refreshing | 6727 | 7148 | 5747 | normal | 1 lines, longest wait 0 s |

Peak per completed run is in the per-worker tables below. Completed runs peaked as follows: 0 of 189 at 8192 MB or more, 9 at 4096 MB or more; the highest 5180 MB on g1-m03. Stalled runs peaked at only 34 to 72 MB, so they were not building.
The coordinator's example holds: g1-m11's current run shows 8209 MB on a 16 GB machine. Its log shows the artifact build running 1890 s at 02:57 and the stage began before that; the total run time is therefore more than 32 min and, from the earlier-finished run at 01:39, started after 01:39. I cannot say the 8209 MB belongs to this run and not an earlier attempt.

## Did a refresh push other work or the memory protection over the edge?

What I looked at, over the same windows as the runs: warden alarms (`memory.json` `lastAlarms`), memory-pressure resumes and `event loop stalled` lines (`sidecars.json` tails), `[capacity]` memory waits and stage stop records (`sender`/`stopBy` in the timings), refusals in `ready.json`.

What the data shows:

- Host memory pressure is `normal` and the warden level `calm` on all 22 workers at the snapshot, including the ones refreshing now. So right now no refresh is holding a machine in pressure.
- One refresh was cancelled by the warden: g1-m12, run 12-20 17:08:29 to 17:10:13, outcome `interrupted`, sender `warden`. The warden alarm at 17:10:09 is `danger/cancel` on a `stage` of 1405 MB. At 17:10:15 the same warden also suspended a `tsc` process (3483 MB) and a granted unit, and resumed the tsc at 17:11:28. This is the one clear case in the window where a refresh and the memory protection met at danger level.
- Other warden alarms that fall inside refresh runs are `report/ceiling` on rustc or local units of about 1.6 to 1.9 GB on g1-m07 (12-20 21:37 to 22:50, 5 alarms). A report is not an action; it says a process went past a per-process ceiling.
- Warden alarms of `danger` level (suspend/cancel of `local-unit`, `tsc`, `granted`) happened on g1-m14 at 12-20 20:23 to 20:25, on g1-m22 at 12-20 23:59, on g1-m10 at 13:33 and on g1-m04 at 18:26. None of those minutes fall inside a repo-mcp run in my data, but the timings files for g1-m14, m10, m04 may be missing runs (see coverage), so I cannot rule out overlap.
- `event loop stalled` lines (1.5 s to 48 s) in the readiness part of the build agent occur in clusters on the workers that are refreshing now: g1-m02 (10 lines 01:55:48Z to 01:58:06Z, max 35 s), g1-m07 (8 lines, max 11.6 s), g1-m14 (3 lines, max 18.6 s), g1-m12 (48.6 s at 01:58:43Z), g1-m15 (13 lines at 23:55:58Z to 23:59:26Z, max 17.3 s, while its run was in progress; the worker then stopped writing at 00:59 local). Each is inside a run in progress. The same line also appears on workers that were not running a repo-mcp stage: g1-m06 (23:24 local, 30 s), g1-m10 (18:50), g1-m17 (19:17), g1-m18, g1-m21, g1-m11 at 02:58:40 (just after the snapshot), and g1-m20 (not Ready). So stalls are not unique to refreshing, but every worker that is refreshing right now shows them, and I cannot separate cause from correlation. The tails keep only the latest lines, so earlier stalls are gone.
- Memory waits: `[capacity]` lines in the current logs show commands waiting for free memory. Only logs written inside the window count: g1-m10 3 lines, longest 22 s (log written 12-20 16:41:31); g1-m13 1 lines, longest 0 s (log written 12-20 23:34:14); g1-m14 49 lines, longest 2345 s (log written 12-21 02:57:50); g1-m15 1 lines, longest 0 s (log written 12-21 00:59:09); g1-m17 1 lines, longest 0 s (log written 12-20 16:00:07). The g1-m06 log is from 12-11 and is excluded. These lines show that the refresh's own commands wait for memory; they do not show whose memory use made them wait.
- Stopped runs: 22 repo-mcp runs in the window were ended by the supervisor as stalled (`sender supervisor`, `stopBy stall`), each after about 10 to 12 min, mostly at 34 to 72 MB peak. g1-m07 had 6 in a row on 12-20 12:02 to 13:07; per worker: g1-m03 3, g1-m07 7, g1-m10 1, g1-m12 2, g1-m16 9. The record does not give a reason such as memory.
- Warden suspend/resume cycles of `bun` processes appear in `fleet-mesh` sidecar tails (SIGCONT after being stopped 20 to 50 s) on g1-m02, m08, m11, m20. They happened at times with no refresh in progress in my data (g1-m11 12-20 02:41, 07:06, 07:33 local fall in a gap of its runs).
- Refusals: current `ready.json` refusal codes are `replica-catching-up` (m01, m21), `loop-failed` (m04, m13), `lease-held` (m12, m20). None says memory or pressure.

What the data cannot show:

- Whether any offloaded job was refused because of a refresh. No refusal history is kept in the files I read. The status text says a refreshing worker keeps serving and stays Ready; I did not test that.
- Memory use over time. `memory.json` is a point-in-time snapshot and `lastAlarms` keeps only the last 8 alarms per worker, so alarms before about the last 8 are lost (many workers show exactly 8).
- Which process on a machine made the pressure. The refresh's peak is the stage's own measure; other work on the machine at that time is not recorded per run.
- Whether event loop stalls in the build agent delayed other work. The line says the loop stood still; nothing here shows who waited.

## What the data cannot tell

- Whether a given run was a refresh of a worker that was Ready at that time, or a rebuild of a worker that was not. Only the final `readyMs` per worker is stored.
- Anything before the retained 40 runs per worker, and anything after a worker's last timings update (see coverage list). The ready logs hold only the latest run.
- The exact start of runs still going; those starts are estimated from counters and are lower bounds for g1-m11.
- The state of g1-m15 after 00:59:13 on 12-21 (no updates since).
- Time spent in back-off between attempts. g1-m13 shows `refreshing` while waiting for the next attempt at the snapshot; I counted only running time.
- Whether a change in a file listed through `include_str!` or a change in the launcher or environment caused a run; I only checked the declared file-name rules against the journals.
- Whether TypeScript edits caused rebuilds through some other path; the stage inputs do not include them.
- Whether the offload refusals the coordinator observed happened during these runs (no refusal log).
- Journal event times are when the authoring machine wrote the event, not when each worker applied it. Replication delay is not in the data.

## Per-worker runs (refreshes)

Columns: start and end local time; duration; outcome; peak MB (from timings; for in-flight, `ready.json`, see note above); digest vs previous run on this worker (changed, same = retry, - unknown); latest input-set change before start and how long before; pressure evidence inside the run window (warden alarms, event loop stalls, stop records). Runs that ended `ok` are marked in the outcome column.

### g1-m02

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 01:23:27 | 12-20 01:24:02 | 35s | ok | 3413 | - | 01:22:29 (57 s) | - |
| 12-20 02:24:45 | 12-20 02:28:00 | 3m15s | stage-failed | 3251 | changed | 02:24:08 (36 s) | - |
| 12-20 02:29:38 | 12-20 02:36:19 | 6m41s | stage-failed | 2872 | changed | 02:29:25 (13 s) | - |
| 12-20 02:36:48 | 12-20 03:58:58 | 1h22m | stage-failed | 2945 | changed | 02:36:40 (7 s) | - |
| 12-20 04:19:00 | 12-20 04:28:45 | 9m44s | stage-failed | 3804 | changed | 04:17:53 (67 s) | - |
| 12-20 04:36:17 | 12-20 04:41:08 | 4m50s | stage-failed | 1771 | changed | 04:35:11 (65 s) | - |
| 12-20 04:49:27 | 12-20 04:57:13 | 7m45s | stage-failed | 2908 | same | 04:47:12 (135 s) | - |
| 12-20 05:20:00 | 12-20 06:41:50 | 1h21m | stage-failed | 2009 | changed | 05:19:53 (7 s) | - |
| 12-20 13:32:40 | 12-20 14:18:46 | 46m06s | stage-failed | 2197 | changed | 13:31:22 (77 s) | - |
| 12-20 16:39:28 | 12-20 16:41:37 | 2m09s | stage-failed | 2700 | changed | 16:38:57 (30 s) | - |
| 12-20 21:02:04 | 12-20 21:03:15 | 1m10s | ok | 3415 | changed | 20:38:42 (1402 s) | - |
| 12-20 21:25:59 | 12-20 21:26:53 | 53s | ok | 3184 | changed | 21:25:17 (42 s) | - |
| 12-21 01:33:17 | running at snapshot | 1h24m so far | running at snapshot (start estimated: repository:command still running after 5072 s at log time) | 6293 | - | 01:32:55 (21 s) | loop-stall x1 (max 29s) |

### g1-m03

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 00:03:43 | 12-20 00:04:38 | 55s | ok | - | - | 00:02:43 (59 s) | - |
| 12-20 00:06:50 | 12-20 00:07:40 | 49s | ok | 5180 | changed | 00:06:18 (32 s) | - |
| 12-20 00:11:52 | 12-20 00:12:28 | 36s | ok | 3417 | changed | 00:08:16 (215 s) | - |
| 12-20 00:17:44 | 12-20 00:18:28 | 43s | ok | 3471 | changed | 00:15:42 (122 s) | - |
| 12-20 00:26:18 | 12-20 00:26:50 | 31s | ok | 3249 | changed | 00:15:42 (636 s) | - |
| 12-20 00:31:10 | 12-20 00:31:38 | 28s | ok | 3460 | changed | 00:15:42 (927 s) | - |
| 12-20 00:33:06 | 12-20 00:33:49 | 42s | ok | 2380 | changed | 00:32:40 (26 s) | - |
| 12-20 00:48:17 | 12-20 00:49:23 | 1m05s | ok | 4557 | changed | 00:47:51 (26 s) | - |
| 12-20 00:53:34 | 12-20 00:54:23 | 49s | ok | - | changed | 00:51:01 (152 s) | - |
| 12-20 01:01:45 | 12-20 01:02:53 | 1m08s | ok | 2006 | changed | 01:00:39 (65 s) | - |
| 12-20 01:12:02 | 12-20 01:12:29 | 27s | ok | 3435 | changed | 01:11:33 (28 s) | - |
| 12-20 01:24:51 | 12-20 01:25:22 | 31s | ok | 3419 | changed | 01:22:29 (141 s) | - |
| 12-20 01:33:30 | 12-20 01:33:55 | 25s | ok | 3464 | changed | 01:31:35 (115 s) | - |
| 12-20 02:22:32 | 12-20 02:23:05 | 33s | ok | 2617 | changed | 02:22:00 (32 s) | - |
| 12-20 02:27:46 | 12-20 03:24:56 | 57m10s | stage-failed | 2430 | changed | 02:26:43 (62 s) | - |
| 12-20 03:48:15 | 12-20 05:41:22 | 1h53m | stage-failed | 2279 | changed | 03:47:53 (22 s) | - |
| 12-20 05:58:55 | 12-20 06:31:06 | 32m10s | stalled | 34 | changed | 05:58:51 (3 s) | stopped by supervisor/stall |
| 12-20 06:58:13 | 12-20 07:08:38 | 10m25s | stalled | 68 | changed | 06:58:09 (3 s) | stopped by supervisor/stall |
| 12-20 07:12:59 | 12-20 07:22:04 | 9m04s | stage-failed | 3003 | changed | 07:12:39 (20 s) | - |
| 12-20 07:22:10 | 12-20 07:24:45 | 2m35s | stage-failed | 2563 | changed | 07:21:42 (28 s) | - |
| 12-20 13:06:49 | 12-20 13:18:42 | 11m53s | stalled | 40 | changed | 13:03:48 (181 s) | stopped by supervisor/stall |

### g1-m07

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 00:52:53 | 12-20 00:54:21 | 1m28s | ok | 3717 | - | 00:51:01 (112 s) | - |
| 12-20 01:02:50 | 12-20 01:04:15 | 1m25s | ok | - | changed | 01:00:39 (130 s) | - |
| 12-20 01:10:56 | 12-20 01:11:18 | 22s | ok | 3342 | changed | 01:10:34 (21 s) | - |
| 12-20 01:11:59 | 12-20 01:12:30 | 30s | ok | 1996 | changed | 01:11:33 (26 s) | - |
| 12-20 01:24:58 | 12-20 01:25:26 | 28s | ok | 1006 | changed | 01:22:29 (148 s) | - |
| 12-20 01:33:50 | 12-20 01:34:15 | 25s | ok | 3400 | changed | 01:31:35 (135 s) | - |
| 12-20 02:49:43 | 12-20 02:53:44 | 4m01s | stage-failed | 2864 | changed | 02:45:33 (250 s) | - |
| 12-20 03:20:19 | 12-20 03:45:42 | 25m22s | stage-failed | 1891 | changed | 03:19:42 (36 s) | - |
| 12-20 04:00:20 | 12-20 04:12:15 | 11m55s | stage-failed | 3031 | changed | 04:00:17 (2 s) | - |
| 12-20 04:17:47 | 12-20 04:27:35 | 9m48s | stage-failed | 2485 | changed | 04:16:58 (49 s) | - |
| 12-20 04:33:08 | 12-20 04:46:43 | 13m35s | stage-failed | 1973 | changed | 04:32:07 (60 s) | - |
| 12-20 04:53:07 | 12-20 05:42:26 | 49m18s | stage-failed | 2252 | changed | 04:52:28 (39 s) | - |
| 12-20 05:53:26 | 12-20 06:25:16 | 31m49s | stage-failed | 1981 | changed | 05:53:03 (23 s) | - |
| 12-20 06:37:19 | 12-20 06:46:05 | 8m45s | stage-failed | 3225 | changed | 06:37:14 (4 s) | - |
| 12-20 07:13:00 | 12-20 07:25:03 | 12m03s | stalled | 51 | changed | 07:12:39 (20 s) | stopped by supervisor/stall |
| 12-20 07:50:44 | 12-20 08:19:39 | 28m54s | stage-failed | 1792 | changed | 07:50:41 (3 s) | - |
| 12-20 09:30:01 | 12-20 09:44:47 | 14m46s | stage-failed | 1928 | changed | 09:28:24 (96 s) | - |
| 12-20 10:05:23 | 12-20 10:12:31 | 7m07s | stage-failed | 1905 | changed | 10:03:56 (87 s) | - |
| 12-20 11:02:36 | 12-20 11:45:38 | 43m02s | stage-failed | 1699 | changed | 11:02:35 (0 s) | - |
| 12-20 11:46:33 | 12-20 11:52:57 | 6m24s | stage-failed | 2682 | changed | 11:46:32 (0 s) | - |
| 12-20 11:53:01 | 12-20 12:00:16 | 7m14s | stage-failed | 3074 | changed | 11:50:22 (158 s) | - |
| 12-20 12:02:12 | 12-20 12:12:22 | 10m10s | stalled | 67 | changed | 12:00:44 (87 s) | stopped by supervisor/stall |
| 12-20 12:12:56 | 12-20 12:23:07 | 10m10s | stalled | 67 | same | 12:12:29 (26 s) | stopped by supervisor/stall |
| 12-20 12:23:43 | 12-20 12:34:13 | 10m30s | stalled | 68 | same | 12:23:15 (27 s) | stopped by supervisor/stall |
| 12-20 12:35:46 | 12-20 12:46:03 | 10m17s | stalled | 45 | changed | 12:34:40 (66 s) | stopped by supervisor/stall |
| 12-20 12:46:39 | 12-20 12:56:49 | 10m10s | stalled | 43 | changed | 12:40:30 (368 s) | stopped by supervisor/stall |
| 12-20 12:57:22 | 12-20 13:07:35 | 10m12s | stalled | 45 | same | 12:56:31 (51 s) | stopped by supervisor/stall |
| 12-20 13:08:08 | 12-20 14:16:48 | 1h08m | stage-failed | 3157 | same | 13:03:48 (260 s) | - |
| 12-20 17:17:11 | 12-20 17:19:53 | 2m42s | stage-failed | 3079 | changed | 17:13:00 (250 s) | - |
| 12-20 19:13:48 | 12-20 19:27:27 | 13m38s | stage-failed | 2533 | changed | 19:07:03 (405 s) | - |
| 12-20 21:32:19 | 12-20 21:50:04 | 17m45s | stage-failed | 1491 | changed | 21:27:26 (292 s) | warden calm/report/local-unit x2 |
| 12-20 22:06:10 | 12-20 22:33:23 | 27m13s | stage-failed | 1800 | changed | 21:58:49 (441 s) | warden guard/report/local-unit x2 |
| 12-20 22:46:31 | 12-20 23:22:36 | 36m05s | stage-failed | 2577 | changed | 22:35:31 (660 s) | warden calm/report/local-unit x1 |
| 12-20 23:35:01 | running at snapshot | 3h23m so far | running at snapshot (start estimated: repository:command still running after 12152 s at log time) | 10662 | - | 23:34:53 (7 s) | loop-stall x3 (max 45s) |

### g1-m10

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 00:26:05 | 12-20 00:26:51 | 45s | ok | 3407 | - | 00:15:42 (623 s) | - |
| 12-20 01:02:22 | 12-20 01:03:18 | 56s | ok | 3450 | changed | 01:00:39 (102 s) | - |
| 12-20 01:08:07 | 12-20 01:08:35 | 27s | ok | 2413 | changed | 01:07:02 (65 s) | - |
| 12-20 01:11:00 | 12-20 01:11:20 | 20s | ok | 3432 | changed | 01:10:34 (25 s) | - |
| 12-20 01:11:55 | 12-20 01:12:16 | 21s | ok | 3428 | changed | 01:11:33 (21 s) | - |
| 12-20 02:21:59 | 12-20 02:34:48 | 12m48s | stage-failed | 1328 | changed | 02:21:56 (3 s) | - |
| 12-20 02:35:13 | 12-20 03:35:19 | 1h00m | stage-failed | 2040 | changed | 02:35:11 (2 s) | - |
| 12-20 03:42:04 | 12-20 04:53:40 | 1h11m | stage-failed | 2357 | changed | 03:40:46 (78 s) | - |
| 12-20 04:57:10 | 12-20 05:57:37 | 1h00m | stage-failed | 1657 | changed | 04:56:06 (64 s) | - |
| 12-20 06:02:13 | 12-20 06:21:45 | 19m31s | stage-failed | 1965 | changed | 06:02:12 (1 s) | - |
| 12-20 06:24:40 | 12-20 06:27:56 | 3m16s | stage-failed | 3038 | changed | 06:21:47 (172 s) | - |
| 12-20 07:21:31 | 12-20 07:34:59 | 13m28s | stage-failed | 3039 | changed | 07:21:19 (12 s) | - |
| 12-20 08:00:17 | 12-20 08:06:50 | 6m33s | stage-failed | 2352 | changed | 08:00:03 (13 s) | - |
| 12-20 08:32:59 | 12-20 08:43:12 | 10m12s | stalled | 70 | changed | 08:32:49 (10 s) | stopped by supervisor/stall |
| 12-20 08:54:57 | 12-20 08:57:15 | 2m18s | stage-failed | 3116 | changed | 08:54:31 (26 s) | - |
| 12-20 09:01:26 | 12-20 09:03:51 | 2m24s | stage-failed | 2660 | changed | 08:57:40 (225 s) | - |
| 12-20 09:14:36 | 12-20 09:19:36 | 4m59s | stage-failed | 1804 | changed | 09:13:09 (87 s) | - |
| 12-20 09:23:52 | 12-20 09:35:13 | 11m21s | stage-failed | 2328 | changed | 09:19:47 (244 s) | - |
| 12-20 10:37:19 | 12-20 10:39:34 | 2m15s | stage-failed | 2212 | changed | 10:37:16 (3 s) | - |
| 12-20 14:47:57 | 12-20 14:49:27 | 1m30s | stage-failed | 1510 | changed | 14:46:44 (72 s) | - |
| 12-20 15:30:21 | 12-20 15:33:42 | 3m21s | stage-failed | 2469 | changed | 15:30:08 (12 s) | - |
| 12-20 16:32:12 | 12-20 16:41:31 | 9m18s | stage-failed | 3593 | changed | 16:31:39 (32 s) | - |

### g1-m11

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 01:02:00 | 12-20 01:04:15 | 2m15s | ok | 2146 | - | 01:00:39 (80 s) | - |
| 12-20 01:59:19 | 12-20 01:59:47 | 28s | ok | 3429 | changed | 01:49:44 (574 s) | - |
| 12-20 04:11:02 | 12-20 04:24:50 | 13m48s | stage-failed | 2145 | changed | 04:09:25 (96 s) | - |
| 12-20 04:35:42 | 12-20 04:43:06 | 7m23s | stage-failed | 1766 | changed | 04:35:11 (30 s) | - |
| 12-20 04:43:11 | 12-20 05:41:16 | 58m05s | stage-failed | 2318 | changed | 04:42:14 (56 s) | - |
| 12-20 06:06:51 | 12-20 06:25:05 | 18m13s | stage-failed | 1818 | changed | 06:06:32 (18 s) | - |
| 12-20 07:15:28 | 12-20 07:31:48 | 16m19s | stage-failed | 2832 | changed | 07:15:02 (26 s) | - |
| 12-20 08:24:06 | 12-20 09:24:17 | 1h00m | stage-failed | 769 | changed | 08:21:36 (149 s) | - |
| 12-20 09:27:34 | 12-20 09:41:53 | 14m18s | stage-failed | 2554 | changed | 09:25:18 (135 s) | - |
| 12-20 09:44:08 | 12-20 09:50:58 | 6m50s | stage-failed | 1556 | changed | 09:43:05 (63 s) | - |
| 12-20 10:23:01 | 12-20 10:27:45 | 4m43s | stage-failed | 3196 | changed | 10:20:55 (125 s) | - |
| 12-20 11:23:22 | 12-20 11:28:12 | 4m50s | stage-failed | 2712 | changed | 11:23:10 (12 s) | - |
| 12-20 11:50:11 | 12-20 11:52:29 | 2m17s | ok | 3752 | changed | 11:49:31 (40 s) | - |
| 12-20 18:20:17 | 12-20 18:21:38 | 1m20s | stage-failed | 3152 | changed | 18:13:56 (381 s) | - |
| 12-20 19:01:22 | 12-20 19:02:09 | 47s | stage-failed | 3231 | changed | 18:50:09 (673 s) | - |
| 12-20 19:20:16 | 12-20 19:21:31 | 1m14s | stage-failed | 1637 | changed | 19:16:51 (205 s) | - |
| 12-20 20:05:55 | 12-20 20:07:09 | 1m13s | stage-failed | 2361 | changed | 19:50:52 (903 s) | - |
| 12-20 21:06:29 | 12-20 21:08:50 | 2m21s | stage-failed | 3525 | changed | 20:38:42 (1667 s) | - |
| 12-20 21:15:29 | 12-20 21:17:36 | 2m06s | stage-failed | 4022 | changed | 21:13:38 (111 s) | - |
| 12-20 21:47:46 | 12-20 21:48:58 | 1m11s | stage-failed | 3288 | changed | 21:47:32 (14 s) | - |
| 12-20 22:44:43 | 12-20 22:47:08 | 2m24s | stage-failed | 2835 | changed | 22:35:31 (552 s) | - |
| 12-20 22:58:03 | 12-20 23:00:03 | 1m59s | stage-failed | 3895 | changed | 22:46:32 (691 s) | - |
| 12-21 01:30:10 | 12-21 01:39:49 | 9m39s | stage-failed | 1250 | changed | 01:28:12 (117 s) | - |
| 12-21 02:25:58 | running at snapshot | 32m16s so far | running at snapshot (start estimated: artifact build still running after 1890 s at log time (stage started earlier, lower bound)) | 8209 | - | 02:17:52 (485 s) | - |

### g1-m12

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 03:47:24 | 12-20 03:55:54 | 8m30s | stage-failed | 1667 | - | 03:47:20 (3 s) | - |
| 12-20 04:01:36 | 12-20 05:15:04 | 1h13m | stage-failed | 2020 | changed | 04:00:38 (57 s) | - |
| 12-20 05:22:09 | 12-20 05:32:40 | 10m31s | stage-failed | 1543 | changed | 05:19:53 (136 s) | - |
| 12-20 05:49:29 | 12-20 06:37:35 | 48m05s | stage-failed | 1850 | changed | 05:49:28 (0 s) | - |
| 12-20 09:28:36 | 12-20 09:32:05 | 3m29s | stage-failed | 2319 | changed | 09:28:24 (11 s) | - |
| 12-20 10:19:53 | 12-20 10:27:04 | 7m11s | stage-failed | 2054 | changed | 10:19:43 (9 s) | - |
| 12-20 10:45:15 | 12-20 10:57:27 | 12m11s | stalled | 46 | changed | 10:45:13 (2 s) | stopped by supervisor/stall |
| 12-20 15:53:33 | 12-20 16:04:09 | 10m35s | stalled | 60 | changed | 15:52:05 (88 s) | stopped by supervisor/stall |
| 12-20 16:49:21 | 12-20 16:49:36 | 14s | stage-failed | 96 | changed | 16:48:50 (31 s) | - |
| 12-20 16:49:51 | 12-20 16:50:17 | 25s | stage-failed | 100 | same | 16:48:50 (61 s) | - |
| 12-20 16:56:20 | 12-20 16:56:40 | 19s | stage-failed | 70 | changed | 16:56:17 (3 s) | - |
| 12-20 17:01:43 | 12-20 17:02:55 | 1m11s | stage-failed | 1647 | changed | 16:59:47 (116 s) | - |
| 12-20 17:08:29 | 12-20 17:10:13 | 1m44s | interrupted | 774 | changed | 17:07:53 (36 s) | warden danger/cancel/stage x1; stopped by warden/None |
| 12-20 17:11:36 | 12-20 17:13:01 | 1m25s | stage-failed | 2214 | changed | 17:11:33 (2 s) | - |
| 12-20 17:28:57 | 12-20 17:34:37 | 5m40s | stage-failed | 767 | changed | 17:28:13 (43 s) | - |
| 12-20 18:13:26 | 12-20 18:14:58 | 1m32s | stage-failed | 2506 | changed | 18:12:57 (28 s) | - |
| 12-20 18:20:04 | 12-20 18:20:30 | 26s | stage-failed | 1345 | changed | 18:13:56 (367 s) | - |
| 12-21 02:49:08 | running at snapshot | 9m07s so far | running at snapshot (start estimated: Run id of current log) | 6323 | - | 02:43:44 (323 s) | loop-stall x3 (max 30s) |

### g1-m13

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 00:10:14 | 12-20 00:10:58 | 43s | ok | 1962 | - | 00:08:16 (117 s) | - |
| 12-20 00:17:18 | 12-20 00:18:10 | 51s | ok | 3433 | changed | 00:15:42 (96 s) | - |
| 12-20 00:40:43 | 12-20 00:41:42 | 58s | ok | 3288 | changed | 00:32:40 (483 s) | - |
| 12-20 01:02:54 | 12-20 01:05:02 | 2m08s | ok | 3558 | changed | 01:00:39 (134 s) | - |
| 12-20 01:11:56 | 12-20 01:12:28 | 32s | ok | 3417 | changed | 01:11:33 (22 s) | - |
| 12-20 01:43:52 | 12-20 01:45:16 | 1m23s | ok | - | changed | 01:31:35 (737 s) | - |
| 12-20 02:40:17 | 12-20 04:14:21 | 1h34m | stage-failed | 2061 | changed | 02:39:56 (21 s) | - |
| 12-20 04:18:56 | 12-20 04:24:59 | 6m02s | stage-failed | 1512 | changed | 04:17:53 (63 s) | - |
| 12-20 04:33:13 | 12-20 04:42:14 | 9m01s | stage-failed | 2340 | changed | 04:32:07 (65 s) | - |
| 12-20 05:07:19 | 12-20 07:47:31 | 2h40m | stage-failed | 2540 | changed | 05:05:11 (128 s) | - |
| 12-20 07:49:47 | 12-20 08:33:37 | 43m50s | stage-failed | 2505 | changed | 07:46:44 (182 s) | - |
| 12-20 08:35:54 | 12-20 08:40:33 | 4m38s | stage-failed | 1830 | changed | 08:33:58 (115 s) | - |
| 12-20 09:06:28 | 12-20 09:15:06 | 8m38s | stage-failed | 1897 | changed | 09:06:07 (20 s) | - |
| 12-20 09:15:20 | 12-20 09:21:44 | 6m24s | stage-failed | 1904 | changed | 09:13:09 (130 s) | - |
| 12-20 09:41:30 | 12-20 10:14:16 | 32m45s | stage-failed | 1806 | changed | 09:41:25 (4 s) | - |
| 12-20 10:16:52 | 12-20 10:54:44 | 37m52s | stage-failed | 1914 | changed | 10:13:56 (175 s) | - |
| 12-20 11:43:07 | 12-20 11:49:02 | 5m55s | ok | 3183 | changed | 11:42:39 (28 s) | - |
| 12-20 22:31:37 | 12-20 23:34:14 | 1h02m | stage-failed | 1266 | changed | 22:31:09 (28 s) | - |

### g1-m14

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 00:01:39 | 12-20 00:02:24 | 44s | ok | 3832 | - | 00:01:16 (23 s) | - |
| 12-20 00:09:21 | 12-20 00:10:19 | 58s | ok | 4227 | changed | 00:08:16 (64 s) | - |
| 12-20 00:17:48 | 12-20 00:18:28 | 40s | ok | 2680 | changed | 00:15:42 (126 s) | - |
| 12-20 00:24:46 | 12-20 00:25:15 | 28s | ok | 2501 | changed | 00:15:42 (544 s) | - |
| 12-20 00:31:07 | 12-20 00:31:39 | 32s | ok | 2167 | changed | 00:15:42 (925 s) | - |
| 12-20 01:01:27 | 12-20 01:02:28 | 1m01s | ok | - | changed | 01:00:39 (47 s) | - |
| 12-20 01:07:40 | 12-20 01:08:16 | 36s | ok | 2605 | changed | 01:07:02 (38 s) | - |
| 12-20 01:43:34 | 12-20 01:44:44 | 1m09s | ok | 4188 | changed | 01:31:35 (719 s) | - |
| 12-20 01:58:53 | 12-20 01:59:16 | 22s | ok | 2383 | changed | 01:49:44 (549 s) | - |
| 12-20 02:29:55 | 12-20 02:50:24 | 20m28s | stage-failed | 4697 | changed | 02:29:25 (30 s) | - |
| 12-20 04:20:47 | 12-20 04:29:23 | 8m36s | stage-failed | 3801 | changed | 04:20:09 (37 s) | - |
| 12-20 04:56:44 | 12-20 05:01:07 | 4m23s | stage-failed | 2555 | changed | 04:56:06 (37 s) | - |
| 12-20 05:10:22 | 12-20 07:04:59 | 1h54m | stage-failed | 2106 | changed | 05:08:43 (98 s) | - |
| 12-20 07:59:30 | 12-20 08:08:09 | 8m38s | stage-failed | 2317 | changed | 07:58:26 (63 s) | - |
| 12-20 08:33:36 | 12-20 08:39:40 | 6m04s | stage-failed | 1750 | changed | 08:33:04 (31 s) | - |
| 12-20 09:13:45 | 12-20 10:04:44 | 50m59s | stage-failed | 2093 | changed | 09:13:09 (35 s) | - |
| 12-20 10:26:48 | 12-20 10:35:07 | 8m18s | stage-failed | 2173 | changed | 10:26:05 (43 s) | - |
| 12-20 17:03:14 | 12-20 17:05:25 | 2m10s | stage-failed | 1894 | changed | 17:03:13 (1 s) | - |
| 12-20 17:11:13 | 12-20 17:12:49 | 1m35s | stage-failed | 2765 | changed | 17:11:06 (7 s) | - |
| 12-20 17:22:57 | 12-20 17:34:43 | 11m45s | stage-failed | 3206 | changed | 17:22:39 (18 s) | - |
| unknown | 12-21 00:41:20 | unknown | failed (source-transient) | - | - | - | - |
| 12-21 02:11:00 | running at snapshot | 47m15s so far | running at snapshot (start estimated: Run id of current log) | 6335 | - | 02:06:01 (298 s) | loop-stall x1 (max 39s) |

### g1-m15

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 00:28:39 | 12-20 00:29:10 | 30s | ok | 2762 | - | 00:15:42 (777 s) | - |
| 12-20 01:40:54 | 12-20 01:42:08 | 1m14s | ok | 4188 | changed | 01:31:35 (558 s) | - |
| 12-20 02:16:03 | 12-20 02:16:58 | 55s | ok | 3836 | changed | 02:13:48 (135 s) | - |
| 12-20 03:34:07 | 12-20 04:39:32 | 1h05m | stage-failed | 1709 | changed | 03:34:00 (7 s) | - |
| 12-20 05:24:56 | 12-20 06:45:55 | 1h20m | stage-failed | 1765 | changed | 05:22:49 (126 s) | - |
| 12-20 22:34:47 | 12-20 22:44:54 | 10m06s | stage-failed | 3678 | changed | 22:33:46 (61 s) | - |
| 12-21 00:53:11 | last seen 12-21 00:59:13 | 6m01s so far | running when last seen (start estimated: Run id of current log) | 7216 | - | 00:51:14 (117 s) | loop-stall x13 (max 17s) |

### g1-m16

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-20 01:32:58 | 12-20 01:33:55 | 56s | ok | 4540 | - | 01:31:35 (82 s) | - |
| 12-20 01:56:47 | 12-20 01:57:14 | 27s | ok | 3440 | changed | 01:49:44 (422 s) | - |
| 12-20 02:20:48 | 12-20 02:21:31 | 42s | ok | 3366 | changed | 02:19:26 (82 s) | - |
| 12-20 02:28:43 | 12-20 03:24:54 | 56m10s | stage-failed | 3201 | changed | 02:28:43 (0 s) | - |
| 12-20 03:45:38 | 12-20 03:50:56 | 5m17s | stage-failed | 2200 | changed | 03:45:25 (12 s) | - |
| 12-20 04:13:09 | 12-20 05:18:48 | 1h05m | stage-failed | 1770 | changed | 04:09:25 (223 s) | - |
| 12-20 05:19:06 | 12-20 05:43:38 | 24m32s | stage-failed | 2164 | changed | 05:18:58 (8 s) | - |
| 12-20 05:59:07 | 12-20 06:01:24 | 2m16s | stage-failed | 1574 | changed | 05:58:51 (16 s) | - |
| 12-20 06:15:44 | 12-20 06:22:00 | 6m15s | stage-failed | 191 | changed | 06:14:47 (56 s) | - |
| 12-20 06:23:30 | 12-20 06:28:33 | 5m02s | stage-failed | 3085 | changed | 06:21:47 (102 s) | - |
| 12-20 06:33:52 | 12-20 07:20:03 | 46m10s | stage-failed | 2091 | changed | 06:33:34 (18 s) | - |
| 12-20 08:02:20 | 12-20 08:47:22 | 45m02s | stage-failed | 2847 | changed | 08:01:39 (40 s) | - |
| 12-20 09:29:36 | 12-20 10:23:24 | 53m48s | stage-failed | 2722 | changed | 09:28:24 (72 s) | - |
| 12-20 10:45:23 | 12-20 10:49:20 | 3m56s | stage-failed | 1881 | changed | 10:45:13 (10 s) | - |
| 12-20 11:11:44 | 12-20 11:22:13 | 10m28s | stalled | 68 | changed | 11:11:41 (3 s) | stopped by supervisor/stall |
| 12-20 15:51:01 | 12-20 15:58:37 | 7m36s | stage-failed | 2217 | changed | 15:49:30 (90 s) | - |
| 12-20 17:14:33 | 12-20 17:23:22 | 8m49s | stage-failed | 2483 | changed | 17:13:00 (92 s) | - |
| 12-20 17:33:26 | 12-20 17:36:48 | 3m21s | stage-failed | 2188 | changed | 17:33:01 (25 s) | - |
| 12-20 18:00:26 | 12-20 18:24:21 | 23m54s | stage-failed | 2017 | changed | 17:58:42 (104 s) | - |
| 12-20 20:44:54 | 12-20 20:51:53 | 6m58s | ok | 1537 | changed | 20:38:42 (372 s) | - |
| 12-20 21:50:27 | 12-20 22:02:51 | 12m24s | stalled | 39 | changed | 21:47:32 (174 s) | stopped by supervisor/stall |
| 12-20 22:03:26 | 12-20 22:13:47 | 10m20s | stalled | 70 | changed | 21:58:49 (277 s) | stopped by supervisor/stall |
| 12-20 22:25:44 | 12-20 22:37:18 | 11m33s | stalled | 67 | changed | 22:10:46 (897 s) | stopped by supervisor/stall |
| 12-20 22:41:56 | 12-20 22:52:40 | 10m43s | stalled | 42 | changed | 22:35:31 (385 s) | stopped by supervisor/stall |
| 12-20 22:59:40 | 12-20 23:01:30 | 1m50s | ok | 42 | changed | 22:46:32 (787 s) | - |
| 12-20 23:07:32 | 12-20 23:24:29 | 16m56s | stage-failed | 2982 | changed | 23:07:09 (23 s) | - |
| 12-20 23:36:25 | 12-20 23:39:53 | 3m28s | ok | 2089 | changed | 23:34:53 (91 s) | - |
| 12-20 23:57:42 | 12-21 00:09:38 | 11m55s | stalled | 72 | changed | 23:46:26 (675 s) | stopped by supervisor/stall |
| 12-21 00:15:48 | 12-21 00:27:51 | 12m03s | stalled | 42 | same | 23:46:26 (1762 s) | stopped by supervisor/stall |
| 12-21 01:27:46 | 12-21 01:39:05 | 11m19s | stalled | 49 | changed | 01:26:44 (61 s) | stopped by supervisor/stall |
| 12-21 01:52:22 | 12-21 02:19:20 | 26m58s | stalled | 71 | changed | 01:34:23 (1078 s) | stopped by supervisor/stall |

### g1-m17

| start | end | duration | outcome | peak MB | digest | latest input change before start | pressure evidence |
|---|---|---|---|---|---|---|---|
| 12-19 23:11:05 | 12-20 00:21:45 | 1h10m | stage-failed | 3483 | - | 23:10:39 (25 s) | - |
| 12-20 00:22:14 | 12-20 00:23:14 | 59s | ok | 4584 | changed | 00:15:42 (392 s) | - |
| 12-20 00:34:35 | 12-20 00:35:19 | 44s | ok | 2063 | changed | 00:32:40 (114 s) | - |
| 12-20 00:53:12 | 12-20 00:54:21 | 1m08s | ok | 3456 | changed | 00:51:01 (130 s) | - |
| 12-20 01:10:57 | 12-20 01:11:14 | 16s | ok | 3164 | changed | 01:10:34 (22 s) | - |
| 12-20 01:11:59 | 12-20 01:12:21 | 22s | ok | 3456 | changed | 01:11:33 (25 s) | - |
| 12-20 01:23:34 | 12-20 01:24:06 | 32s | ok | 2104 | changed | 01:22:29 (64 s) | - |
| 12-20 01:29:11 | 12-20 02:02:12 | 33m01s | stage-failed | 3300 | changed | 01:28:33 (37 s) | - |
| 12-20 02:17:00 | 12-20 02:17:47 | 46s | ok | - | changed | 02:13:48 (191 s) | - |
| 12-20 02:20:48 | 12-20 02:21:24 | 35s | ok | 3477 | changed | 02:19:26 (82 s) | - |
| 12-20 02:26:27 | 12-20 02:45:09 | 18m41s | stage-failed | 4320 | changed | 02:26:14 (13 s) | - |
| 12-20 04:30:41 | 12-20 05:10:14 | 39m33s | stage-failed | 1866 | changed | 04:30:39 (1 s) | - |
| 12-20 05:23:11 | 12-20 06:59:29 | 1h36m | stage-failed | 1719 | changed | 05:22:49 (21 s) | - |
| 12-20 15:53:35 | 12-20 16:00:07 | 6m31s | stage-failed | 2211 | changed | 15:52:05 (90 s) | - |

## repo-mcp runs on workers that never reached Ready (not counted)

| worker | start | end | duration | outcome | peak MB |
|---|---|---|---|---|---|
| g1-m20 | 12-20 02:56:38 | 12-20 02:57:18 | 40s | stage-failed | 1255 |
| g1-m20 | 12-20 03:42:04 | 12-20 03:59:32 | 17m27s | stage-failed | 558 |
| g1-m20 | 12-20 04:10:47 | 12-20 04:23:41 | 12m54s | stage-failed | 2325 |
| g1-m20 | 12-20 04:24:06 | 12-20 04:34:30 | 10m23s | stage-failed | 2653 |
| g1-m20 | 12-20 04:35:37 | 12-20 05:41:19 | 1h05m | stage-failed | 1956 |
| g1-m20 | 12-20 05:43:38 | 12-20 07:18:39 | 1h35m | stage-failed | 1966 |
| g1-m20 | 12-20 07:21:11 | 12-20 07:27:39 | 6m28s | stage-failed | 3392 |
| g1-m20 | 12-20 19:21:32 | 12-20 19:24:23 | 2m51s | stage-failed | 2466 |
| g1-m20 | unknown | 12-21 00:43:25 | unknown | failed (stage-failed) | - |
| g1-m20 | 12-21 02:16:00 | running at snapshot | 42m14s | running at snapshot | 6204 |

Scripts and intermediate files: `/private/tmp/claude-501/s/894398857286/scratchpad/refresh-measure/` (journal.py, changes.py, collect.py, analyze.py, pressure.py, report.py).

## Coordinator check (12-21 03:25)
- **Inputs checked in the code.** The `repo-mcp` stage lists `readyNativeSourcePathsV1` as its inputs ("Rust sources, manifests, lock files and embedded schema and text data below the declared roots"). Inside data directories such as `🧬️schema` that means every JSON file, whether or not any Rust file includes it.
  - So the 02:48 refresh on g1-m11 was most likely started by the JSON files of round 11: the remote-operation `🧬️schema/🔣️.json`, `🌡️load/🧮️need/🧬️schema/🔣️.json` and `🏛️sealed/🌳️state/🧬️schema/🔣️.json`. None of them is included by Rust (checked with `rg include_str`).
  - The TypeScript files did not start it.
- **The input set is wider than what the native build reads.** A schema change that no Rust file includes still starts a native reinstall (`repo run repo-mcp:install`) on every worker. The clean fix: derive the inputs from what the native build actually reads, i.e. the `include_str!`/`include_bytes!` closure or cargo's dep-info, instead of from folder names. This is an open measurement: how many of the 13,232 input changes were JSON that no Rust file reads.
- **The faster start does not remove this cost.** Stage 1 of the content-addressed state shortens the TypeScript promotions, which took about 70 s of the 132.8 s worker run, prototype case A 81–157 s → 10–34 s. The `repo-mcp` refresh is a native build and install, and Stage 1 does not touch it. What would cut it is the narrower input set above, plus adopting the green generation the install flight publishes instead of building on every worker.

## Refreshes caused by files the native build does not read

Follow-up measurement, read-only, same snapshot window as above (12-20 00:00 to 12-21 02:58). Scripts: `nr1.py` to `nr4.py` in the scratchpad folder.

### 1. The set of files the native build reads

**Dep-info (`*.d`) files used.** All under `/Users/ueli/Documents/semio/.cache/b/r/m/u/l/d/b/{release,debug}/build/<crate>/<hash>/out/*.d`. There are 18,197 `.d` files under `.cache/b/`; for each crate and target name I took the newest one. That gives 1097 release files and 1513 debug files. Paths in them are workspace-relative; I normalised the `..` segments and dropped files outside the workspace.

- Release: written 12-19 13:55 to 12-20 18:25 (12-19 to 12-20). The newest is about 8.7 h older than this measurement (12-21 03:11); the oldest about 37 h.
- Debug: written 12-19 17:11 to 12-21 03:05. The newest is minutes old; the oldest about 34 h.
- Only crates that were compiled on this machine have a `.d` file. A crate that was not built here has no entry, so the dep-info set can miss files a native build on another platform reads. There are no `deps/*.d` files in the target folders, only the ones under `build/*/out/`. These include test and integration-test targets, so the set is wider than the `repo` binary alone. I cannot say which of the files belong to the `repo` binary only.

| set | files listed | of which not `.rs` / manifests |
|---|---|---|
| dep-info release | 12677 | 1178 |
| dep-info debug | 11470 | 912 |
| dep-info release + debug | 20197 | 1965 |
| scan of `include_str!`/`include_bytes!` (rg --type rust over the whole repo, excluding target, .cache, node_modules, .git; relative paths resolved against the `.rs` file; target must exist) | 23599 | 22634 |

The scan found 29,366 macro uses with a literal path; 38 targets do not exist and were dropped. Macros that build the path with `concat!`/`env!` are not found by the scan.

**How much they differ.** Over the non-source files of the whole repo: dep-info 1965, scan 22634, in both 840, only in dep-info 1125, only in the scan 21794. The scan is much larger because it covers every crate and test in the repo, built or not; dep-info covers only what was compiled. The 1,125 dep-info-only files are read through something other than a literal `include_str!`/`include_bytes!` path; I did not trace how.
Restricted to the files the stage counts as input today (15,494 files on disk, of which 7,701 are not `.rs`/`Cargo.toml`/`Cargo.lock`/`build.rs`): dep-info 468, scan 1,644, both 468, dep-info only 0, scan only 1,176, neither 6,057. So for the stage's own input files the scan contains everything dep-info shows, and adds 1,176 files from crates that were not built here or whose macro lives in test code. The release set alone has 53 of those 7,701.

**Rule used.** "Read by native" = a `.rs`, `Cargo.toml`, `Cargo.lock` or `build.rs` file, or a file in the dep-info set (release or debug), or a file in the scan set. "Not read" = every other file the stage counts as input. This union is the careful choice for the claim "not read": a file only counts as not read when no evidence says it is read. Because the scan includes crates and tests that the `repo` binary may not use, this errs towards fewer "not read" files. The dep-info-only variant is given as a sensitivity check.

### 2. Input changes in the window

| rule | read by native | not read | share not read |
|---|---|---|---|
| dep-info + scan (primary) | 8327 | 4905 | 37.1% |
| dep-info only (sensitivity) | 7346 | 5886 | 44.5% |

Of 13232 input changes, **4905 (37.1%) were changes to files the native build does not read** (primary rule). All are `.json` files, 4682 named `🔣️.json`. They touch 4788 distinct files. 4697 of them are first appearances of a path in the journal (`put-new`), 202 are edits and 6 are deletes. That points to a mass creation or move of schema files, not repeated edits to the same file. I did not check what that was. The changes are concentrated: 12-20 06:00 to 08:59 holds 3963 of the 4905.

### 3. Refreshes caused only by files the native build does not read

Method: for each refresh with a known start, take every input change anywhere in the fleet between the start of the same worker's previous repo-mcp run and this run's start (the window used in the trigger analysis; for the first run in the window I used the previous run kept in the timings file, from before 12-20). A refresh counts as "only not read" when it has at least one change in that window and every change is not read. Hours are the run durations clipped to the window, as in the main summary (61.9 h in total).

| class of refresh (primary rule) | refreshes | worker-hours | share of 61.9 h |
|---|---|---|---|
| only not-read changes | 9 | 0.10 | 0.2% |
| both read and not-read changes | 172 | 57.73 | 93.3% |
| only read changes | 34 | 3.65 | 5.9% |
| no input change since previous run (retries) | 6 | 0.24 | 0.4% |
| no previous run known | 2 | 0.16 | 0.3% |
| start unknown (not timed) | 1 | 0.00 | 0.0% |
| total | 224 | 61.9 | 100% |

**Result: 9 of the 224 refreshes, 0.10 worker-hours (0.17% of 61.9 h), came only from files the native build does not read.** With the dep-info-only rule: 10 refreshes, 0.11 h (0.18%).

Those 9 runs: g1-m03 12-20 00:11, g1-m03 12-20 00:17, g1-m03 12-20 00:33, g1-m13 12-20 00:17, g1-m13 12-20 00:40, g1-m14 12-20 00:17, g1-m14 12-20 01:58, g1-m16 12-20 01:56, g1-m17 12-20 00:34. All ended `ok`, with a median duration of about 43 s. Three are on g1-m03, two each on g1-m13 and g1-m14.

**Retries that followed such a refresh** (same digest as the previous run on that worker, chained): 0 runs, 0.00 h. None of the 9 was followed by a retry. In the whole window only 7 runs repeated the previous digest.

Reading: almost no refresh was caused by not-read files alone. The windows between runs are long (most refreshes failed or stalled and were retried later), so almost every window holds at least one `.rs`, manifest or read-data change next to the not-read ones. 172 refreshes (57.7 h, 93% of the hours) had both kinds of change. I cannot say from this data how long those would have taken without the not-read changes. A refresh with mixed changes would have happened anyway, since the read changes alone change the digest. The not-read changes would only matter for the refreshes in the table above, or if the stage ran less often because of the not-read changes alone.

Limits: the classification depends on the dep-info set being complete for crates built on other machines and platforms (it is only from this machine); the scan can only find literal paths; window attribution assumes a change that landed before the previous run's start was already in that run's digest, and ignores replication delay between machines; the 13,232 changes are fleet-wide, not per worker.

### 4. Top 15 not-read paths and folders

By file (changes per file). The counts are flat: the most-changed file has 18 changes.

| changes | path |
|---|---|
| 18 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json` |
| 13 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🧬️schema/🔣️.json` |
| 6 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧬️schema/🔣️.json` |
| 5 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧬️schema/🔣️.json` |
| 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📖️texts/🔣️.json` |
| 4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/⏸️release-yield/🧬️schema/🔣️.json` |
| 4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json` |
| 4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧬️schema/🔣️.json` |
| 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧬️schema/🔣️.json` |
| 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🧾️claim/🧬️schema/🔣️.json` |
| 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🧬️schema/release-progress.json` |
| 3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧹️disk-sweep/🧬️schema/🔣️.json` |
| 3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧫️fixtures/🔣️.json` |
| 3 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪫️unmounted/🧬️schema/🔣️.json` |
| 3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🔣️.json` |

By folder (changes to files directly in the folder). Folders are mostly `🧬️schema` directories.

| changes | folder |
|---|---|
| 18 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema` |
| 13 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🧬️schema` |
| 9 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🧬️schema` |
| 9 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema` |
| 6 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧬️schema` |
| 6 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧬️schema` |
| 5 | `🧰️framework/🔨️modules/🧵️job/🎟️context/🪙️loan/🧬️schema` |
| 5 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema` |
| 5 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧬️schema` |
| 5 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/📥️capture/🧬️schema` |
| 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📖️texts` |
| 4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/⏸️release-yield/🧬️schema` |
| 4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema` |
| 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧬️schema` |
| 4 | `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🧬️schema/🛠️modeling` |

By area (first six path levels), top 6, for scale: `📚️library/🏗️build` 1280; `📚️library/⚡️caching` 688; `📚️library/🧪️tests` 206; `📚️library/🎛️commands` 94; `📚️library/⚖️laws` 90; `📚️library/🗂️workspaces` 88.

## Coordinator conclusion (12-21 03:55)
- **Narrowing the inputs alone would have saved almost nothing: 0.10 h of 61.9 h (0.17%), 9 refreshes.**
  - 172 refreshes, 57.7 h (93%), had at least one change the native build really reads, so they would have run anyway.
  - The 4,905 unread JSON changes, 37% of all input changes, almost always came together with read changes.
- **Where the hours go:**
  - 64 successful runs took about 0.8 h in total, with a median of 43 s.
  - The rest, about 61 h, are failed runs (130, median 9 min), stalled runs (22, median 10.6 min) and runs still going.
  - Every worker builds the native code itself, and most of these builds fail or stall. A new input burst arrives about every 9 minutes, and a refresh starts about 65 s after it.
- **The lever is therefore that workers do not build at all.** They adopt the generation that was built, tested and promoted once, which is the sibling's part. The cause of the 130 failures is a separate open question.
- **The narrower inputs (my part) are still needed, but as the adoption key, not as a saving.**
  - Adoption needs the worker's digest and the generation's digest over the same inputs to match.
  - With today's wide set, 37% of the input changes are JSON files that no crate reads. Any of them that differs between a worker and the generation would make adoption miss for no reason.

## Why refreshes fail

Read-only. Scope: the 130 `stage-failed` and 22 `stalled` runs among the 224 refreshes (12-20 00:00 to the 02:58 snapshot). Scripts: `fail1.py` to `fail3.py` in the scratchpad folder, run with `nice -n 15`.

### What could and could not be read

- **Run logs under `.cache/f/runs/<id>/`:** none of the worker run ids exists on this machine (g1-server keeps only its own 8,174 runs). One mesh call was made, `listing` of `.cache/f/runs` on g1-m10. It answered `protected`, so worker run logs are not reachable. I made no further mesh calls. (That one call took 83 s because the `repo` command itself first ran its own install check.)
- **What is left:** `ready-log-repo-mcp-failed.txt` and `-stalled.txt` per origin hold only the latest failed and latest stalled run, about 200 lines each. Together with `ready-timings.json` (exit, outcome, peak) that gives a log for **15 of the 152 runs**: 10 of the 130 failed runs and 5 of the 22 stalled runs. For the other **120 failed runs (48.3 worker-hours, 78% of the 61.9 h) no error text exists in the store.** Their cause is unknown. I did not extrapolate from the 10.
- **Exit codes (timings, all 152):** 128 failed runs exit 1, 2 exit with no status (g1-m11 12-21 01:30, g1-m12 12-20 05:22), all 22 stalled runs exit 130 (the supervisor's stop signal).
- **Rule used for "cause":** the error that ended the run. Earlier errors that forced the path (for example a promotion that was refused) are listed as "preceded by". The system's own `First failure (...)` and `Cause:` lines were used when present. Where the log shows the rustc error code, I give it.
- **Run window:** durations are full run durations, so one run that began before 12-20 00:00 is counted whole here.
- Post-snapshot and out-of-count logs are listed at the end of the table. g1-m07's run (12-20 23:33 to 12-21 03:02) was still running at the snapshot, so it is not among the 130.

### Causes found in the 15 logged runs

| # | cause (normalised) | runs | worker-hours | workers | first to last start | example run id and log | state tonight | adoption removes it |
|---|---|---|---|---|---|---|---|---|
| R1 | Install door: machine signing requirement. `Repository installation unavailable: Native release does not satisfy the machine signing requirement` (exit 2, g1-m02); `Verified native release receipt required` (ref 3acdec74, g1-m16, preceded by a deferred promotion and a rejected green generation) | 2 | 0.32 | g1-m02, g1-m16 | 12-20 16:39 to 23:07 | `20261220T153934161Z-34312-96fp81`, `/Users/Shared/semio-store/v1/origins/g1-m02/ready-log-repo-mcp-failed.txt` | open (see below) | no |
| R2 | Install door: the live tree could not be promoted and no green generation could be adopted. `Internal error: [green] the live tree could not be promoted and no green generation of darwin-arm64 could be adopted (incompatible \| unrestorable); nothing is compiled from a tree that cannot be loaded` (ref 07dabe96 or 32a542f3). Preceded by: promotion deferred, `The tooling publication did not get 2048 MB in 300 s` (g1-m10); promotion refused, `requires one complete captured source without held files or unresolved holes` (g1-m14); `ENOENT` on a missing import while promoting (g1-m13). Adoption failed because of `incompatible` contract files (m10, m14) or five rejected generations, signing (m13) | 3 | 1.39 | g1-m10, g1-m13, g1-m14 | 12-20 16:32 to 22:31 | `20261220T153216170Z-88407-2bocyk`, `/Users/Shared/semio-store/v1/origins/g1-m10/ready-log-repo-mcp-failed.txt` | open for memory deferral, signing and incompatibility; fixed for the ENOENT part (see below) | no |
| R3 | Compiling the live tree: `error: could not compile semio-framework-value-derive (lib)` and `semio-framework-value-control-reply (lib)`, then `Frozen release Cargo preflight failed: Held Cargo check failed with exit 101` (ref 8c2e9220). The rustc message is cut off in the log; no error code is visible. Preceded by a rejected green generation (signing) and a green-heal claim that timed out | 1 | 0.17 | g1-m15 | 12-20 22:34 | `20261220T213451511Z-85997-ufq6ed`, `/Users/Shared/semio-store/v1/origins/g1-m15/ready-log-repo-mcp-failed.txt` | unknown: the rustc text is not in the log | yes |
| R4 | `Rust crate semio-framework-repo-cli has 18714 active source lines before compilation. The limit is 18500.` | 1 | 0.04 | g1-m03 | 12-20 07:22 | `20261220T062213644Z-37672-wwov6p`, `/Users/Shared/semio-store/v1/origins/g1-m03/ready-log-repo-mcp-failed.txt` | unknown (see below) | yes |
| R5 | `bun test`: `Undeclared compiler-captured physical Source read refused: {"scope":"outside","path":null,"sourceCount":4615}`. Preceded by `could not promote the current live tree (status unstable ...); it runs the newest sound snapshot ... and compiles nothing` | 1 | 0.01 | g1-m12 | 12-20 18:20 | `20261220T172007668Z-60393-u5syns`, `/Users/Shared/semio-store/v1/origins/g1-m12/ready-log-repo-mcp-failed.txt` | open: the same message was g1-m12's `lastFailure` at 12-21 02:59:15 (sourceCount 4619) | no (it fires in the snapshot and adoption path, which adoption keeps) |
| R6 | `TypeError: undefined is not an object (evaluating 'policy.labels[language]')` in `native-build/📣️diagnostics/🟦️.ts:13` (ref 7e8386ce), raised while cargo compiled. Preceded by one file held back at its last proven bytes (`mcp/build/release/🟦️.ts` imports an export that did not exist yet) | 1 | 0.11 | g1-m17 | 12-20 15:53 | `20261220T145340917Z-16968-fuql7t`, `/Users/Shared/semio-store/v1/origins/g1-m17/ready-log-repo-mcp-failed.txt` | probably fixed (see below) | yes |
| R7 | `the process of the stage vanished without an exit status` (no signal, no exit) | 1 | 0.16 | g1-m11 | 12-21 01:30 | `20261221T003011651Z-1850-zyhysk`, `/Users/Shared/semio-store/v1/origins/g1-m11/ready-log-repo-mcp-failed.txt` | unknown: one case, no cause recorded | unknown |
| R8 | Stalled in the install door: `Waiting for the repo install, N s elapsed`, then `The repo install was cancelled`, `Stopped by this readiness supervisor: stall`. Exit 130, peak 34 to 72 MB, 10 to 32 min. The log does not say what the install waited for. 5 logged; all 22 stalled runs have the same exit, peak and duration signature (the logs of the other 17 are gone) | 22 (5 with log) | 4.65 (22 runs); 1.2 (the 5 with log) | g1-m16 (9), g1-m07 (7), g1-m03 (3), g1-m12 (2), g1-m10 (1) | 12-20 05:58 to 12-21 01:52 (last ended 02:19) | open: still happening at 02:19 on g1-m16, after the last edit of the reinstall door code (12-20 17:58) | no |
| R9 | No log kept | 120 | 48.32 | all 11 | 12-19 23:11 to 12-20 22:58 | none | unknown | unknown |

R9 profile (from timings only): by peak memory, 4 runs under 500 MB, 40 at 500 to 2,000 MB, 69 at 2,000 to 3,500 MB, 7 at 3,500 MB or more; by duration, 4 under 1 min, 32 at 1 to 5 min, 49 at 5 to 30 min, 35 at 30 min or more. Most reached 2 GB or more, so they got past the door and into real work. That is not proof that they were compile errors. 35 of them started between 02:00 and 04:59 on 12-20. 24 failed runs started between 05:00 and 08:00, the time of the g1-m04 mass edit; I have no log from that hour to say whether they were half-landed edits.

Out-of-count logs (worker not Ready, or run still going at the snapshot):

| cause | worker | start | log |
|---|---|---|---|
| R2 chain: promotion refused (unstable), generation 667df093162a rejected for signing, `unrestorable`, green-heal timeout, Internal error ref 32a542f3 | g1-m20 | 12-20 19:21, 3 min, exit 1 | `20261220T182135586Z-10537-60ex66` |
| E0599 `no method named sync found for struct Log` in `reinstall/🦀️.rs:357` (crate `semio-framework-repo-cli-build-request`) | g1-m07 | 12-20 23:33 to 12-21 03:02:47, stage-failed (ended after the snapshot) | `20261220T223309232Z-50065-cbs5gw` |

### Fixed tonight or open: the evidence

Method: search of the live tree (read-only) and the replica journal (all origins, `hlc`, `path`, `sha256`). I did not compile anything, so "fixed" means the source now looks right, not that a build passed.

- **R2, ENOENT while promoting (g1-m13, 22:31): fixed.** The missing imports are `remote-cache/🏷️retention/🔢️versions/🟦️.ts` (journal: created 12-20 21:12:54 by g1-server) and `test-rust/📸️retained/🚚️transport/🧊️partition.ts` (created 04:55 by g1-m03). Both exist in the tree now. The run started at 22:31, after both files were created, so g1-m13 saw a replica that had not caught up (g1-m01 and g1-m21 refuse with `replica-catching-up` now). This is the "half-landed edit" shape, but here it is replication lag, not a peer's overwrite. I found no blind-overwrite evidence in the logs I have.
- **R2/R1, signing: open.** The strings come from `mcp/installation/generation/🚪️dispatch/🦀️.rs`, `identity.rs` and `mcp/build/🟢️green/🟦️.ts`. These were edited 12-20 11:06 (g1-m03), 11:53 (g1-server) and 17:57 (g1-server). Rejections were logged after that: g1-m20 at 19:24, g1-m15 at 22:44, g1-m16 at 23:24, g1-m13 at 23:34, six distinct generations (the last, 3669c9c53d83, was published 22:54). A newer generation, 2886ec299c05, was published 12-21 02:17. No worker log shows it accepted or rejected, so nothing shows the problem gone.
- **R2/R1, promotion deferred for 2,048 MB: open.** At 03:15 the current logs of g1-m07, g1-m12 and g1-m14 show `waiting ... to grow the reservation from ~420 MB to 2048 MB: not enough free memory`. g1-m14 has waited 2,345 s in one log.
- **R2, `incompatible` and `unstable` promotion: unknown.** g1-m15 at 00:53 still logged `excluded by predicate incompatible (3 contract file(s) differ)`. Nothing says what changed since.
- **R3, value-derive compile (g1-m15): unknown.** The rustc text is cut off. The journal has no change to `🌱️value/✨️derive/` sources after 12-20 08:02 (g1-m04 wrote 26 of them 06:16 to 08:02). I could not confirm the coordinator's "compiling since 17:52" from the store; nothing in these logs mentions that time.
- **g1-m07 E0599 (`sync`): fixed in tree.** `reinstall/📜️diagnostics/🦀️.rs:81` now has `fn sync`, and `reinstall/🦀️.rs:357` calls it. Both files match the journal head (sha `74309430192a` and `4eddccc50cb7`; last edits 17:33 and 17:39 on 12-20). m07's capture, taken at 23:33 or later, still saw the struct without the method, so it was a stale or half-landed capture on that worker. Not rebuilt to confirm.
- **R4, line limit: unknown.** The limit (18500) sits in `⚡️caching/🔣️policy.json`, edited once at 13:08 on 12-20 (after the failure) and still 18500, equal to the number in the message. No later log shows the message. A count of the lib's `.rs` files from the newest dep-info gives about 13,350 lines by my own rule, which does not match the tool's rule (18,714), so I cannot compare.
- **R6, TypeError: probably fixed.** The file was changed at 16:54 (g1-server), after the 15:53 failure. Line 64 now reads `diagnostics.const.labels[language]`, not the `policy.labels` form of the stack. No later log shows the error, but g1-m17 has had no repo-mcp run since 16:00.
- **R5, undeclared Source read: open** (recurred 12-21 02:59:15 on g1-m12).
- **R8, stalls at 34 to 72 MB: open.** The text comes from `admission/🔁️reinstall/🦀️.rs`, edited 23 times 12-20 07:03 to 17:58. Stalls continued after the last edit (g1-m16 01:52 to 02:19).
- **R7, vanished process: unknown.**
- **Memory (warden, kill, OOM): not found in the 15 logs.** No log line names OOM or a kill. The one warden cancel in the window is g1-m12 12-20 17:08:29 (outcome `interrupted`, not one of the 152). Pressure was `normal` at the snapshot. The memory effect that is visible is waiting (promotion deferral, `[capacity]` waits), not kills.
- **`parent_booking_authority`: unknown.** The name does not appear in any worker log or `ready.json` in the store. The tree defines and calls it in `host-capacity/🎫️gate/🧒️child/🦀️.rs` and four other files, but no journal or log link ties it to a failed run.
- **Duplicate-macro breaks: unknown.** No log contains `defined multiple times` or a macro duplicate error. The compile errors that are in the logs are E0599 (m07) and the cut-off value-derive failure (m15).

### Which causes adoption would remove

Adoption here means: a worker takes a generation that was built, tested and promoted once and never compiles. Judged from the log lines above, not from the code of the adoption path.

- **Removed:** R3 (compile of the live tree), R4 (line limit, checked before compilation), R6 (cargo compiler diagnostics). Together 3 logged runs, 0.32 worker-hours. The compile errors would still happen once, on the builder.
- **Not removed, because they are in the install or adoption step itself:** R1 (signing of the native release or generation), R2 (promotion refused or deferred, no adoptable generation), R5 (it fires on the path that "compiles nothing"), R8 (waiting for the install door). Together 28 runs (22 stalled, 3 R2, 2 R1, 1 R5), 6.4 worker-hours. Several of these (R1 signing, R2 incompatible/unrestorable) are exactly why a worker fell back to compiling or failed, so adoption would make them the main blockers rather than remove them. R8 hold times should shrink if fewer installs compile, but the door stays.
- **Unknown:** R7 and the 120 unlogged runs (48.3 h). A share of those may be compile failures, but nothing in the store says so.

What the data cannot show: the cause of 120 of 152 runs; whether any failure came from a peer's blind overwrite on 12-20 06:46; whether adoption would have succeeded for any run (that depends on a signed, compatible generation existing, and six were rejected tonight).
