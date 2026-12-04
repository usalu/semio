# Graph Reservation Readmission Audit

The observed resident PID 58419 had a new 6,553 MiB graph-plan request in the broker queue, while the old graph-plan grant was absent. Worker PID 9409 was absent and its 937/3,600 slice observation was stale; the inspected host-log tails did not establish its exact exit cause. This sample demonstrates readmission, not a retained old reservation or a verified Warden cancellation.

The 6,553 MiB request equals the declared 40% cap of a 16,384 MiB host. The same sample had negative broker spare while Cargo owners were active, so the numeric request alone does not establish a bad estimate. The isolated grant-floor suite passed five tests and 69 assertions, including its independent Python model and retention of a measured peak over re-admission. No cleanup or estimation defect was reproduced, and no policy, job or process was changed.
