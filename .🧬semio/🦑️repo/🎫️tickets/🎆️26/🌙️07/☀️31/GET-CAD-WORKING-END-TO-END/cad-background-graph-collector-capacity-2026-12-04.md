# Detached graph collection uses batch capacity

The live History test-file request repeatedly listed interactive `gc` requests ahead of its 1,663 MB host reservation. The optional graph collector lowered the OS scheduling priority, but its Repo grant still entered at interactive priority. The cache collection route already takes an exclusive, nonblocking admission lease for exact detached graph collection.

The build entry now passes background capacity scheduling only when it holds that admission lease. The resulting grant is batch, so optional graph maintenance shares the batch queue with other agent work. The leased continuation priority is retained. Explicit cache commands, readiness and emergency disk recovery still use their original capacity policy.

The regression read the persisted grant for an explicit collector and a detached collector under the same interactive environment. The detached grant failed as interactive before the fix. Afterward, 7 targeted host capacity tests passed with 63 assertions, including a SQLite reference for the two priority cases. The entire graph and product collector launch suite passed 16 tests with 127 assertions, including public entry route single-flight. Existing live commands had already loaded their own source, so no change to their queued priority has been verified.

Dev's active graph restored 52 checkpoints and reached 153,606 distinct source observations during this turn. Its endpoint still refused HTTP. History's local grant remained pending. The signed cache preview on g1-server PID 39102 remained live and its progress advanced to `1796399576020`. It supplied no terminal estimate at the last read.

## History terminal result and scan follow-through

- Repo ended the History test-file attempt with exit 3 and a structured `not-run/capacity` result after 900,003 milliseconds of host admission wait. The frozen snapshot was `f5a610d9658d`, and Repo recorded 296 unchanged relevant files. No tests ran. One replacement, PID 31445, is active behind Pane PID 73269 and import progress PID 19967. This keeps the retry from making another concurrent 1,663 MB request while these CAD gates are already pending.
- The original cache preview client returned exit 2 with a timeout after 1,200 seconds. The worker's signed result remained running and advanced to `1796399823066`, beyond the client's last sample. A read-only watcher now follows the same request `39c55fcc235e` to a signed worker terminal. It sends no new maintenance requests.
- Dev's replacement attempt reached 73 completed owner checks and reused 66 checkpoints. Port 6020 still refused the direct probe. Pane's own watcher observed graph grant `tssx1X2EEElofmm0aE5Slw` and remained in its admission wait.
- One graph cache collector with the expected scope remained present when inspected. A scoped Git whitespace check for the priority change passed with the filesystem monitor disabled for that invocation. I retired the redundant stalled read-only diff client.
