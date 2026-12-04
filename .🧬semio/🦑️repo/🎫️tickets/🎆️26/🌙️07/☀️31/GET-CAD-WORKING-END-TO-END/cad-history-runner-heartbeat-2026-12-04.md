# CAD History runner heartbeat loss

The scheduler journal identifies History runner PID 83153 by its process birth and ticket `cf349270-a728-4561-9381-d90ea94d8340`. Its last heartbeat was 2026-12-04T08:35:16.422Z. The warden suspended that process at 2026-12-04T08:36:43.048Z and resumed it at 2026-12-04T08:37:26.193Z. The scheduler emitted the loss at 2026-12-04T08:37:30.951Z with pause evidence accepted.

The recorded pause credits 43.145 seconds. That leaves 91.384 seconds without a heartbeat against the 90-second limit, including 86.626 seconds before suspension and 4.758 seconds after resume. This is consistent with the normal expiry rule. The warden journal has the matching suspend and resume and no cancel for this birth. The History command ended with runner loss and produced no assertion verdict. The cause of the pre-suspension heartbeat gap remains unverified.

The client heartbeat loop and its native-work callback share one event loop. Instrumenting the event loop delay and the time spent waiting for the store writer in the same journal clock would differentiate blocked native preparation from a blocked heartbeat transaction. Use that evidence to isolate the responsible phase or heartbeat execution path. The current scheduler already preserves verified paused intervals and refuses to revive an expired runner.
