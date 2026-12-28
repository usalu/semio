# Release capacity audit at 11:55 UTC

Canonical run `20261228T073033489Z-85447-0ngd90` remains in the native warden queue: PID 85632, minimum 2,304 MB, approximately 15,904 seconds waited and a sampled 3,106 MB admission shortfall. Legacy `repo scheduler status` showed no queued or running jobs; it is not the native warden queue. The native status reports no idle grants, and `repo service host status` reports no running graph service. No snapshot has been asserted from this check.

The largest observed interactive grants are MCP stdio PIDs 46621 and 88884, charged approximately 2,282 MB and 1,005 MB, recently resumed in a different session. Dependency sync PID 41965 holds a 4,096 MB essential reservation but the contemporaneous charge row accounts for 853 MB observed and zero unrealized MB; its nominal reservation is not evidence that 4,096 MB would be released for this admission. These are live shared operations, not proven stranded or owned by the release. The service and queue status provide no supported idle release-owned process to retire.

The warden sample was calm and retained the live grants; no automatic forced cancellation was warranted by this observation. The queue’s estimated release time is a dynamic forecast, not proof that an interactive service will end. No process, grant, source or policy was changed.
