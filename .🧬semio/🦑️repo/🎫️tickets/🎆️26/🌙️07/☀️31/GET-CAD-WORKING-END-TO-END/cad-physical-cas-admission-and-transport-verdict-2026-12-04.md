# Physical cache admission and verified transport

The settled Linux preflight returned a fresh HTTP 507 for CAS object `9e086baab710eab96733106c3dbb26abdd72e7e04a9d2eec055adf5bb8ef1bf7`. The cache host reported 9.91 GiB free and a 9.91 GiB hard reserve. The transport stopped before worker admission. Both Linux preflight tests and the browser remain pending.

The authenticated cache status now carries the sampled physical free bytes and policy reserve when the CAS host can measure them. The status uses the same partition and reserve functions as the existing 507 diagnostic. The server test reproduced the missing field, then passed against the actual hosted store and two validators. It checks read authentication and rejects malformed capacity facts. The two status tests passed with 31 assertions.

The Linux recovery watcher now requires a fresh measurement of free bytes above reserve. Accepted writes are still recorded, and they cannot override a full partition. Eight watcher tests passed, including SQLite-independent cases at the reserve and with a stale sample. Watcher PID 79698 is live in session 59702 and has submitted no additional preflight. It confirmed the scheduler closure and is waiting for the cache server to expose the capacity field. The cache's published disk closure has changed while its old process is still serving.

The capacity-managed scheduler harness passed 13 tests and 75 assertions. It executes the real worker and scheduler, preserves structured verdicts under an optional 413 or 507 diagnostic-log refusal, preserves streamed output and the notice, and refuses mandatory output failures. The result is in `🗑️generated/cad-checkout-verdict-short-log-retry.log`.

The Windows readiness supervisor still reports dependency setup. Its most recent completed stage log showed 6,700 MB free on the Windows volume. A signed dry-run request for stale ticket output, leaked images and unit cache is active in session 70194. The existing Windows preflight watcher remains live under PID 91172.

Dev CAD's standard launch is still in graph preparation and port 6020 remains closed. Hub is still live. The active native Engagement build has emitted 899 Cargo artifact records for 560 distinct package and target pairs. Its backing volume reclaim reported that all remaining compiler units were held, and the run has no named test census yet.

The Windows submitter reported preview request `3de8bff3f022` still requested at its 40-second observation limit. It has no signed pickup or reclaim estimate yet.
