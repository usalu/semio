# Detached Idle Cache Collector Recovery

At 2026-12-04 01:17 CET, the host capacity gate showed three older `repo cache gc --idle` requests for the live checkout in addition to the current fleet sidecar's idle collector. The three older requests belonged to PID 1 adoptees, had no child processes, and held no capacity grant. The newest detached request had been alive over 1 hour 40 minutes. A different Warden-owned request was explicitly reclaiming 10 GiB from the unit and Cargo stores. The current source already has a single idle collector lease and immediate host admission. The stale waiters were still resident in paths that had entered the ordinary capacity queue.

Rechecked each process start token, command, parent, checkout directory, child list and exact capacity waiter before graceful termination. Sent SIGTERM to [72785, 61864, 92142]. Verified process termination for [72785, 61864, 92142]. Capacity queue entries still visible at the check were []. The active sidecar collector PID 85780 and Warden reclaim PID 51724 were left in place. No cache directories or leases were removed manually.

## Direct command gate at 01:20 CET

The root CLI admitted commands before it entered the owned invocation’s existing idle policy. The directly launched collector therefore reached the ordinary waiting gate before it could acquire the idle lease or request immediate admission. The direct and owned boundaries now share the same admission wrapper. It requests immediate admission only for `cache gc --idle` and translates only the typed busy result into a quiet, normal return. Explicit collection and real failures keep their original handling. The owned invocation still takes the single-collector lease for the work.

Both idle collector suites passed with 10 tests and 47 assertions, including the independent Python model. The real live `repo cache gc --idle --dry-run --area=retired` exited zero. Its final output was `Host capacity for command is not free at once (this agent session already holds its share of the memory reservations); it does not queue and tries again at a later idle moment`. The previously terminated collector PIDs remained absent from the capacity queue.
