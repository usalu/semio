# Status Responsiveness at 19:51 UTC

On 2026-12-20, one worker-status probe timed out while launchd still listed PID 6291. An immediate second probe succeeded with the same service PID and client PID 6308. A concurrent detailed fleet-status query could not finish its workers, fleet and rates readers, so that particular query supplies no readiness verdict. This repeats the observed intermittent response problem; it does not show a service exit or justify a restart.

The live replica daemon remained PID 36025, and checkpoint generation 3545 contained 19,652 queued rows. The promotion file still had the older local digest. Continue the catch-up and investigate event-loop blocking on converged source before reinstalling the service.
