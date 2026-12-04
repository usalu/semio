# Signed collection cancellation on fleet handover

Cache preview `39c55fcc235e` passed through a cache process handover with a last signed `running` record. The requester eventually derived `expired`. The worker still supplied no signed terminal. A requester timeout and a replacement process do not establish which work the previous process finished.

Fleet pickup now owns one active pickup at a time and exposes a stop that cancels it and waits for publication to finish. Both cache and worker-ready sidecars call that stop during shutdown. The worker verifies request signatures before starting and does not claim another request once the pickup is stopping. A hard process kill can still prevent an outgoing worker from signing a final result.

The new cancellation test failed before the stop existed. Afterward, 8 focused fleet tests passed with 182 assertions, including independent schema validation of a signed cancelled result and coverage for busy and expired requests, ordinary withdrawal, and lock evidence. The scoped whitespace check passed.

The local cache production closure after this change measured `58ca171ef4224cf43bfd1ba5678d2e16e93c4c7d4731afe7e7db6d47902496d4`. Deployment remains outstanding. The existing observer still awaits the previously replicated backing-floor closure `fb8c63365019`. The expired scan was not restarted, and no new maintenance request was sent.

Pane compiled a native framework dependency and reported the scheduler writer queue behind the active Import Media job. Import Media remains in its Cargo runner without a named verdict. CAD Dev still has no HTTP readiness.

## Import Media result and successor

The exact mounted Import Media test-file attempt reached its Cargo runner, then exited with child status 137 after a memory-warden cancellation of PID 15829. Repo recorded alarm `15829.401f9b0b@1796401470006` for compressed-memory danger. It had no named assertion verdict. The frozen source was `ca19d4629c97`, with 296 relevant files unchanged on the live tree. I found no other Import Media owner and queued one retry, PID 27700, behind History PID 31445 and Engagement PID 36537. Import Progress independently began capturing its own source snapshot. The Pane job was still active after publishing its writer-queue wait log.

The observed backing-floor cache build `fb8c63365019` remains present on disk but the running service still reports `88882605257f`. Its read-only rollout watcher was confirmed live. Dev's local port 6020 still refused the direct probe.
