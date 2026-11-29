# H230 result and handover (07:45-12:45, 11/29): no generation published in my window

## Timeline
- 07:45-08:26 read 54384 (old code, farm 0, 21.7 % owners): cancelled 08:26 by an owned repository:command (coordinator restart), not the sidecar. Sidecar started read 41605 at 08:30:58 (gap 4.5 min).
- 08:54 FARM ENGAGED read 41605: workers 9 in wave 1 (5411/10456, 1388 s). Ended 09:20:45 by SIGINT/SIGTERM from outside (landing train), owners 426 flat, wave 5537/10486. Read 26175 started 09:25:56 (gap 5 min).
- 10:29:49 read 26175 stopped by the sidecar: read-stop.json memory-overrun (silent 610 s; parent 8177 MB vs 6144 MB); farm 9 workers, last wave 5568/10486. Read 24232 started 10:37:13 (gap 7 min; first read with H225+H239+H242/A).
- Read 24232: wave 1 5413/10458 in 2682 s (parent 6887 MB, farm 9, adopted 336/365), wave 2 5461 (+48, 1300 s, parent 10477 MB), wave 3 5868/10817 (+407, parent 3521 MB); pool snapshots busy 1: 2528, busy 2: 702, busy 3: 380 (H239 works, was never above 1). Owners 428/5093 flat after wave 1. Stopped 12:28 by the sidecar: memory-overrun, silent 302 s, inference 5/48 of the 4th batch (old overrun rule; H241 not live in it).
- Read 70770 started 12:33:48 (runner 70760), the first read after H241? not verified. At 12:41 no wave yet, no read-stop.json, image 19.4 GiB free.
- Watch loop hung 09:25-10:10 once (one watch.sh run blocked; loop now bounds each run).

## Not done
No generation published; SEAL DONE steps (repo-mcp:build/install, fleet adoption check) not run. GRAPH IMAGE FULL never triggered (19-20 GiB free throughout).

## Handover
- Watcher: `NOFARM=1 zsh T/🧰️scripts/H230/loop.sh <read pid>` (running on 70770 as of 12:41; appends read-watch.md every 10 min, exits on pid change / read-record status / pid gone / image < 1 GiB). `T/🧰️scripts/H230/snap.sh` prints waves, pool snapshots, farm lines, read-stop.json.
- Every read since 09:20 died of memory-overrun or external cancel before sealing; owners phase (428 -> 5093) has not been reached in any read after the waves, because the parent overruns first. Check whether H241 is live for read 70770; that is the decisive factor.
