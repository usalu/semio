# Scheduler ticket process custody, December 20

Two concurrent Linux sandboxes each reported a process with PID 2 and distinct PID namespace inodes. The observer's signal-zero check succeeded against its own PID. A bare PID therefore did not identify the subject from the other sandbox.

The scheduler now records the Linux PID namespace alongside the runner PID and start token. Its default observer skips PID, queue and stopped-state probes when it cannot identify that process in its own namespace. Default warden pause inspection uses the same guard. Records from other namespaces and records without namespace evidence keep the existing heartbeat expiry. The schema accepts the new field without requiring it for already persisted records. Pause evidence is keyed by namespace, PID, and start token.

The focused Bun run passed three tests and 19 assertions, including a real stopped child, a real exited child, and a foreign process record that ages out by heartbeat. A broader run passed 35 of 36 tests with 1,459 assertions. The remaining test tried to write its deliberately paused kernel-lock fixture and got EPERM. The focused run is in `🗑️generated/scheduler-pid-namespace-tests-dec20.log` and the broader run is in `🗑️generated/scheduler-pid-namespace-broader-tests-dec20.log`.

The old launcher reported a background promotion in flight. These tests execute the updated source. The direct Cargo SIGTERM events and managed runner losses were not traced back to the demonstrated collision. Separate Cargo attempts through the registered tool launcher use the pinned tool and their original lockfiles without depending on the direct-command route.
