# 🗒️ Plan list: stage overlays on the hub (`~/.l/3f08`), 28 December 2026, 21:10

Read only; nothing was removed. Script: `overlay-plan.py`. The stage comes from the hash in the name; "held by" from open lock files.

| Overlay | last use | age h | stage | stage folder | held by | |
|---|---|---|---|---|---|---|
| st-agent-14aee6 | 26 08:28 | 60 | common-batch-5a-stage | there | - |  |
| st-agent-17a5de | 26 09:11 | 60 | common-batch-5a2-stage | there | - |  |
| st-agent-0f43fc | 26 10:22 | 58 | norm-repair-stage-compile | there | - |  |
| st-agent-cc32f9 | 26 10:43 | 58 | common-batch-5a3-stage | there | - | .real |
| st-agent-3bfd56 | 26 15:11 | 54 | dispatch-stage | there | - |  |
| st-agent-4ea50b | 26 15:12 | 54 | hubload-stage | there | - |  |
| st-agent-c2ddc9 | 26 15:35 | 53 | growth-loop-stage | there | - |  |
| st-agent-e8a51d | 26 16:21 | 52 | ? | gone or renamed | - |  |
| st-agent-9532de | 26 16:34 | 52 | common-batch-6a-stage | there | - |  |
| st-agent-5c81bb | 26 16:44 | 52 | upload-stage | there | - |  |
| st-agent-0169b1 | 26 16:49 | 52 | cache-wedge-stage | there | - |  |
| st-agent-581476 | 26 16:53 | 52 | replica-created-stage | there | - |  |
| st-agent-2bdbd8 | 26 17:34 | 51 | serve-last-good-stage | there | - |  |
| st-agent-a44edd | 26 17:44 | 51 | remote-charge-stage | there | - |  |
| st-agent-362ec0 | 26 19:02 | 50 | fleet-observation-stage | there | - |  |
| st-agent-df5d29 | 26 19:18 | 50 | ? | gone or renamed | - |  |
| st-agent-6a875b | 26 19:35 | 49 | first-aid-stage | there | - |  |
| st-agent-75e8be | 26 19:42 | 49 | ? | gone or renamed | - |  |
| st-agent-6c68bf | 26 20:04 | 49 | common-batch-5a4-stage | there | - |  |
| st-agent-94e8e6 | 26 21:28 | 47 | 5a5-source-stage | there | - |  |
| st-agent-a5db86 | 26 22:15 | 47 | lost-work-fem-stage | there | - |  |
| st-agent-945415 | 26 22:59 | 46 | check-7-stage | there | - |  |
| st-agent-a919d8 | 26 23:03 | 46 | ? | gone or renamed | - |  |
| st-agent-2e7a19 | 26 23:24 | 45 | 5a5-1-stage | there | - |  |
| st-agent-8d1e3c | 26 23:25 | 45 | crates-day-stage | there | - |  |
| st-agent-672133 | 27 00:27 | 44 | ? | gone or renamed | - |  |
| st-agent-c5fa2e | 27 03:20 | 42 | fem-on-diagnostic-check-stage | there | - |  |
| st-agent-29cbab | 27 03:58 | 41 | norm-repair-stage-minimal-compile | there | - |  |
| st-agent-0930a1 | 27 04:20 | 40 | workers-stay-awake-stage | there | - |  |
| st-agent-8191c2 | 27 05:04 | 40 | gate-upload-run | there | - | .real |
| st-agent-a246ec | 27 05:32 | 39 | asif-dependencies-stage | there | - | .real |
| st-agent-966ab5 | 27 06:17 | 39 | unit-timeline-test-stage | there | - |  |
| st-agent-6609d1 | 27 06:17 | 39 | m10-overwrites-stage | there | - |  |
| st-agent-9fdebe | 27 06:50 | 38 | rce-check-stage | there | - |  |
| st-agent-df8a70 | 27 07:18 | 38 | tsx-loader-stage | there | - |  |
| st-agent-f1747c | 27 07:44 | 37 | typecheck-native-stage | there | - |  |
| st-agent-a90850 | 27 07:45 | 37 | sets-check-stage | there | - |  |
| st-agent-94cfa6 | 27 07:52 | 37 | check-b7-stage | there | - |  |
overlays 38 older than 72 h: 0 older than 24 h: 38

## What this means

- **None is due today.** The ordinary rule of `overlay-collector-stage` (and of live) is: older than 72 hours beyond the 2 newest. The first is due on 29 December at 08:28, the last on 30 December at 07:52.
- **No lock is held.** That is not a proof that nothing is open in them: open files and mounts were not checked here. The collector checks both, compares every file and saves what exists nowhere else.
- **The gain is unknown and probably small.** Files are clones of the checkout. Private bytes (`ATTR_CMNEXT_PRIVATESIZE`, checked with an invented clone) seen in three overlays, each cut off by a time limit, so lower bounds: 158 MiB (`581476`), 5 MiB (`cc32f9`), 92 MiB (`94cfa6`, nearly all `.🧬semio/🌐hub`). Not counted: the file system's own records; `581476` alone has over 26,000 folders and 42,000 links.
- Overlays still wanted by a stage are rebuilt by the next run; new runs use the `pool-*` folders.
