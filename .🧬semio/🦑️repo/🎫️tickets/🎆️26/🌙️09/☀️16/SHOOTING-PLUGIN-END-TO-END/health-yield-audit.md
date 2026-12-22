# Compile health yield audit

The compile-health round owns an AbortController for each job and starts healthYieldWatchV1. After consecutive busy polls the watcher aborts the controller; the round records that job as yielded, publishes its record, and later rounds share unfinished jobs again. Completed job records are published after every job. The sidecar runs healthWatchV1 with its role signal.

healthBusyV1 regards warden pressure as busy, otherwise requires local scheduler demand and zero idle remote compile slots. A fleet reporting idle compile slots can therefore prevent this automatic yield while local capacity admission remains blocked; this is a source-level explanation, not a measured cause of this particular wait.

The public fleet schedule help exposes no targeted job yield/cancel command. Signalling only the Cargo child does not invoke the watcher and could be recorded as a failure rather than yielded. Signalling the sidecar role cancels the broader health role and is not a targeted sweep operation. No supported manual preemption preserving the exact yielded semantics was established. No process or record was changed.
