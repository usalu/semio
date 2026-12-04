# Metal Native Runner Loss, 2026-12-04

The native Metal run reported status 137. Its `metal.log` records a host memory warden SIGKILL of the `bun --eval` runner, PID 41568, with reason `danger` and trigger `compressed`. The report says kernel memory pressure was critical and swap throughput was 104.89 MB/s. The process held 523 MB, within its 3320 MB grant, and was selected because the host was in danger. This establishes the immediate termination cause; it does not establish a Metal code defect or test outcome.

The consistent source snapshot was `sha256:cf6556a9bf8a` (178258 files). Cargo had started compilation, most recently logging `semio-framework-value-native-clone-engine`, and its test command had been running over 90 seconds. No completed test result was recorded. The log also shows scheduler writer queue contention. During the run 674 snapshot input files changed on the live tree; the recorded result applies only to that snapshot. Cargo.lock writeback was reported with a concurrent live edit preserved.

The companion centered-mesh attempt exited 1 before its command started because a consistent fresh source snapshot could not be obtained. The history-capability attempt exited 1 with `Original nested build caller authority required`; these are separate results and do not explain the Metal SIGKILL.

Recovery: coordinate with the other controller, allow host pressure and competing expensive workloads to subside, then run one native-only Metal validation through `repo` with a fresh consistent snapshot and examine the actual compiler or test result. Avoid duplicate retries or stopping processes without coordination. No code change is supported by this evidence.

Evidence: `🗑️generated/native-runner-loss-recovery-2026-12-04/{metal.log,metal.status,outcomes.json,centered-mesh.log,history-capability.log}`. Generated logs are transient; this report preserves the findings.
