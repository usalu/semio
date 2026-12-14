# Graph Worker Exit Audit

Worker 90509 last wrote its slice log at 21:54:04.950 UTC; worker 98007 last wrote at 22:02:15.010 UTC. The latter wrote 40 owner checkpoints with no declines, then recorded failed partial graph memo cleanup preserving 1,227 owner facts. No underlying exception or signal is present in its slice log; repeated heavy-owner messages said the memory plan left no room for a 4,096 MB child. This does not establish the exit cause.

Warden GC run `20261213T220435265Z-4822-i5nmev` removed `scratch/98007-owner_facts-9KKBZ7` at 22:04:35 UTC, about 140 seconds after the last worker log, so that removal cannot explain its earlier exit. Other GC runs removed similarly named entries for 99987 and 99078, whose liveness at removal was not established. Owner-facts pages use the process-PID-named scratch owner and unlink their page file while open where supported, so zero-byte scratch is not proof of missing live page data.

The later live host log `host-03b5ddd5d213.log` reports nine graph checkpoints declined and three lost with `disk-headroom`: 452,980,736 bytes available against 644,140,236 reserved plus 73,292,484 requested. This is a separate confirmed persistence constraint. No cleanup or process change was performed.
