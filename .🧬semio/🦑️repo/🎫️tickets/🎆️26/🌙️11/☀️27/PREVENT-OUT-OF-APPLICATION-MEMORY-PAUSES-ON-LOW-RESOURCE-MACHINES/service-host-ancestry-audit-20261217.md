# Service Host Ancestry Audit

A bounded live process sample found eight separate PID-1-parented Repo door trees with the same `repo service host run` arguments. Their sealed child PIDs were 8716, 16234, 45619, 58711, 67911, 70014, 76921 and 85883. Only PID 70014 had an observed TCP listener on 127.0.0.1:6090, a named Unix service socket, a reaper child and a matching current capacity grant labeled `graph-service` with a 1,536 MiB reservation. The other sampled children had no named listener or direct child and no matching grant by PID in the bounded reads. They are separate same-command processes; the observations do not establish their intended service generations, current wait reason, or that any can safely be retired.

The seven non-listening children each showed approximately 111–122 MiB RSS, in addition to their door ancestors. RSS is a per-process observation, not a physical tree or host-reclaim measurement. No process or service was stopped, and no signal was sent.

## Owner and Lifecycle Follow-Up

The canonical `runHostServiceCommandV1` owns `repo service host start|status|stop|run`. The host is pinned to its implementation; its documented reload starts a successor and drains the old service after replacement proof. The observed runtime directory held one descriptor, naming PID 70014, implementation `76045b4176be400485a5bbed36e32e64e86d6dfbb08370594e0c3b3f6bab3c64`, the checkout root and launchd owner PID 69988. Its `busy: 0` field was last written at 08:41 local and is not a current authenticated status. Multiple generation-specific start-lock files and different sealed implementations are consistent with repeated starts, but do not establish why the other processes remain alive.

The supported read-only `repo service host status --json` queried PID 70014 through its current descriptor and confirmed launchd owner PID 69988, zero in-flight work and zero queued work. The host reported that a reload failed because replacement implementation `a3fb38903ca4` did not answer. This did not establish the ownership or state of the other seven trees.

The documented `stop` enumerates live descriptors and signals all selected processes, then unloads service jobs. A narrow retirement command for unregistered launcher processes remains unavailable. Before treating a process as stale, correlate its PID and start identity to its generation, startup and lease records, and establish whether a pending start, active owner or in-flight work is present.

The authenticated status reported reload state `failed` since epoch 1797483989307 ms, next implementation `a3fb38903ca4...`, with reason `no service answers on a3fb38903ca4`. This reports the service's observed outcome; it does not identify why the replacement failed to answer.
