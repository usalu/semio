# Fleet smoke readiness

One read-only fleet status snapshot at 2026-12-27 07:54:54 UTC found no known available Windows or Linux worker. Linux g1-m04 was offline with host data 248,480 seconds old (last reported 7,716 MB available). Windows g1-m05 was offline with host data 8,850 seconds old (last reported 23,116 MB available). These historical values cannot establish current memory headroom. g1-m09 had unknown platform and no host data; g1-m19 was offline with unknown platform.

Worker readiness was incomplete: the workers section timed out and why-not-ready returned that the fleet store could not be read. Exact checkout/source freshness therefore cannot be confirmed for these workers. This is a point-in-time read; no task, checkout operation or polling was performed.
