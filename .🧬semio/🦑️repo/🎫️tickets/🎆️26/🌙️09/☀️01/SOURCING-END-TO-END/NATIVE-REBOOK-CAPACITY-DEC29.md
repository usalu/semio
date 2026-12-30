# Native snapshot rebooking, 20:36 UTC

The active native-child-repaired log reaches the completed dependency synchronization and reports removal of source cut 5384c8eb15e1. Its snapshot then waits to rebook the 768 MB command reservation. At 17 seconds its own log reports raised host memory pressure and -1169 MB spare against the 2457 MB floor; this is a physical-admission reason, not a reported lease conflict.

At 20:36:29 UTC the read-only repo leases status reports Sourcing PID 32381 with a 768 MB command grant and 791 MB observed, shared image, rustup and Cargo registry holdings, floor 2457 MB and 302 MB headroom. It lists six other memory waiters, no lease wait-for edges, no cycles and no violations. The same-time repo capacity status --json --charges returns native-unavailable, so its richer charge breakdown cannot independently confirm whether any amount is stale or double-counted. The grant listing while the run reports rebooking is an observation, not by itself proof of a duplicate charge.

No ticket-owned stale resource or safe corrective process action was established. The observed gate is consistent with host memory contention; the status samples do not prove the absence of an accounting defect. No process, lease, policy or cache was changed.
