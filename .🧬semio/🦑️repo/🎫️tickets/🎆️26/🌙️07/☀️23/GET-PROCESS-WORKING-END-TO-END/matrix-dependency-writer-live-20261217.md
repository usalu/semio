# Matrix Dependency Writer Observation

A bounded live process read found matrix PID 64374 waiting with dependency command child PID 74620. Its competing dependency writer PID 55164 had been alive for about 20 minutes. At the first sample, the writer had a direct `tar` child packing the `409dfa8744561caf498a` generation under the `process-20261217` dependency store with a list in the fleet install blob directory. The source `packFleetUnitV1` streams this tar through gzip and hashing to a temporary content-addressed blob. Seven seconds later that tar had exited and the writer's CPU time had increased from 11:26.24 to 11:26.78. This establishes current work and a completed child transition, not successful fleet publication or readiness.

The observed capacity records named writer PID 55164 as `dependencies/ensure`, reserving 3,497 MiB with 775 MiB observed, and matrix PID 64374 as `root:dev process-matrix`, reserving 1,792 MiB with 1,108 MiB observed. These records are point observations and are not independent total process-tree memory measurements.

No supported intervention was established; the active owner was left running. No session output was consumed, and no process was signalled or restarted.
