# Local replica live-cut lapse

The five-minute observation is not the declared freshness cadence. `🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts` requires a cut no older than 30 seconds and a two-second publisher heartbeat. In the current native daemon source, the main loop calls `LiveCut::tick` each turn; the idle hint is 50 ms and failure backoff is capped at 30 seconds. The extra `LiveCut::beat` for work inside a turn is called at `publish-file` progress markers, not by an independent general heartbeat.

Receipt `20261228T171204231Z-44411-0t2fys` read the existing local watchdog and records without changing them. The boot watchdog was fresh, PID 23215 was in `phase:run`, `step:turn`, with `lagMs:107463`, and its last progress was 18237/25028. Both `replica-status.json` and `replica-cut.json` had the identical wall time `1798477806766`, 117 seconds old. The earlier request at 17:10:07 had observed the prior cut at 319 seconds, so the daemon subsequently did publish once; it is now spending another long interval within a main turn. The watchdog itself is live while its loop pulse and cut are stale. The recorded daemon start `1798102919157` predates the current source, so its exact compiled implementation must not be inferred from the current file.

This evidence does not establish which work inside `turn` is responsible, whether the progress counter is current, or a supported non-restart command that safely forces a new truthful cut. The remote operation client already waits for a valid local cut under the declared policy; manually updating the record would fabricate custody. A fresh reader result after the daemon returns to its publication point is the admissible evidence. No daemon, scheduler, build or Pages files were altered.
## Brief valid checkpoint on the next turn

The canonical reader accepted a checkpoint 11 seconds old at 17:35 UTC (20261228T173536813Z-9439-qcwmx1). The earlier 17:30 sample was 203 seconds old and refused (20261228T173055833Z-84151-if871n). The replica can still publish accepted checkpoints in short windows. The Forms lock writer and build remained queued, and neither reading is evidence of a remote compiler claim.

