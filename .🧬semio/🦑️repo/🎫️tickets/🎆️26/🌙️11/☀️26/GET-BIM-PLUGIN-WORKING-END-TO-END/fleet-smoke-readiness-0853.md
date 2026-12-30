# Fleet readiness at release 37

One read-only snapshot at 2026-12-27 08:53:24 UTC did not establish an available, exact-source Windows/Linux or higher-memory macOS worker for release cut 7aa6269949bf. Linux g1-m04 was offline (host record 251,990 seconds old; readiness record 527,751 seconds old, last backoff). Windows g1-m05 was offline (host record 12,360 seconds old; readiness record 409,072 seconds old). Their last available-memory figures are stale and do not establish current headroom.

The 32 GiB g1-server was live but marked busy: 97.8% CPU, load 50.42, 15,324 MB available, three active executions. Offload status described it as busy with one 1,536 MB slot, but no readiness row was returned for it and exact release-cut source equivalence was not established. The workers section was incomplete after its 5-second reader timeout; why-not-ready could not read the fleet store. No task, checkout or service change was made.
