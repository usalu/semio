# Rel22 snapshot admission observation

On 2026-12-27 the 2,560 MiB candidate passed normal initial admission and compiled dependencies. The first snapshot-2 window requested 3,059 MB growth against a 5,619 MB forecast and a 2,560 MB parent; it reported NOT RUN after 140 seconds. The automatic warm retry reached a second window with the same request and reported NOT RUN after 138 seconds. Neither result is a Rust source error or measured compiler peak.

The unit offload journal records infrastructure fallbacks at the cache health check with HTTP 401 during both windows. No successful CAS upload, accepted remote execution, or local snapshot compilation is evidenced. The repo Cargo retry remains owner-controlled.

A separately prepared full-parent readiness option is described in `POC-RELEASE-READINESS.md`; no duplicate release or product change was made during this watch.
