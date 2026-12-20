# Native Stage and Worker Status

The readiness kill log records that the stage runner sent SIGTERM to a native-stage process tree on 2026-12-19 after 600 seconds with neither output nor CPU time. This explains at least one historical exit 143; it does not prove why that process became inactive.

The latest readiness state instead records attempt 415 as `source-transient`, exit 1, caused by the green-generation adoption refusal. Its retry time had already passed when inspected, and the state contained a standing request for native; the latest native completion was older than the failing digest. The worker-status installation log reported that a new service did not answer and the prior loaded service was restored. The scheduler has independently listed this worker as active, so its general readiness label does not prove the latest native or status-service stage succeeded.

The replica reported 38,375 incoming files, down from 42,116 during the investigation. The original full verification remained live.
