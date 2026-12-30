# Codebase build observations

The dashboard reads the repository’s build telemetry through bounded native readers. Run records supply timings and terminal state for selected repository build verbs. Compile-health reports add completed worker compilation jobs, and fresh owner-pool reports show active worker jobs. Project and target are projected only when the producer supplies a validated task name. The API does not include raw command lines, log lines, credentials, or workstation paths.

Critical-path duration comes from a recorded Bazel or Cargo timing summary. Those summaries report aggregate critical duration and sometimes the number of units. The dashboard exposes an empty task list when the producer did not record the path itself. The separately labeled Cargo lockfile path counts internal dependency steps without assigning durations or treating development-dependency cycles as timed build steps.

The phase breakdown uses the newest complete snapshot in each bounded recent native-build phase ledger. Exclusive phases and residual time make up elapsed time. Rows recorded within Cargo sum work across workers, so they can exceed elapsed time. The dashboard preserves this distinction.

The per-worker cache counters summarize the latest hour of sampled unit activity. Each worker’s published metrics may include its local cache size. The dashboard host adds its own CAS census, including object count and measurement timestamp. Shared remote cache entries and bytes come from the fleet-wide ring and are not attributed to individual workers. Worker telemetry does not publish an inventory of individual cached artifacts.

The first fleet read has a 12-second budget. Later reads return the latest snapshot while one refresh runs in the background. Incomplete refreshes keep previously observed counters with stale markers and clear any current execution counts that could not be verified.

Four synthetic Rust tests and the independent AJV phase fixture check passed. A read-only native smoke on the live workspace reported 22 workers, 96 runs and 11 phase reports. The build collector took 3.75 seconds cold and 99 milliseconds warm on that run. It printed only aggregate counts and durations.
