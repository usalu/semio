# Graph run-alone follow-up

Read-only inspection on 2026-12-26 of component run 20261226T193148626Z-24743-3sjzqu found repeated run-alone waits and no process data in that request’s progress. The current slice-pool implementation gates a run-alone load on active === 0, so a wait while another pool worker is active is expected. The available status does not identify which plan owns that worker, so a same-plan deadlock is neither established nor excluded.

The official repo service host status reports resident PID 71185, code identity 2a66499d0f0e, three running requests and no waiting requests. Capacity samples show its child PID 44529 actively performing graph closure work: CPU advanced from about 513 to 728 seconds across samples; it has child PID 46225 at about 210 CPU seconds. Their latest resident memory was about 3.6 GB and 0.9 GB respectively. Host-log progress reported graph:slice-worker repository:graph-closure-proof. Status does not expose a worker-to-plan mapping.

The resident loader digest equals the promoted loader in current.json, but this does not prove that the captured source matches the live tree. Service help says stopping drains running requests; status says launchd owns the resident and it ends after 1800 seconds idle. Do not stop or hand over the resident during active owner work based on these observations. Continue observing the worker and wait for an owner result; only reconsider cancellation for an identified independent request or confirmed lack of progress. No restart, build, or service mutation was performed.

Checks: repo service host status; repo capacity status; read-only current slice-pool source and host logs.
