# Graph owner progress

The active host log reports 160 of 1121 owners done: 0 present, 0 fetched, 160 inferred locally, 961 wanted from the fleet and one stale. The inference stage processes project owners, separate from the earlier durable discovery checkpoints. A remote record with missing leaf pieces is inferred locally. A contemporaneous message shows one project waiting for memory headroom; the pool shares memory and cores with the read and yields to higher-priority requests.

The exact relationship between the user-facing taken counter and pool completion was not verified. Do not equate durable discovery checkpoints with completed project inference. No supported operator action was identified that accelerates the already-running phase without restarting it or interfering with another holder; retain the run and monitor its progress.

At the 21:17 host-log sample, fleet adoption reported 4,669 looks, zero adopted, 3,128 faults: 2,881 unavailable and 247 transport. Separately, 44 records were incomplete and log entries repeatedly identified missing fleet-cache leaf pieces; those records were inferred locally. This supports an unavailable fleet-cache service as the dominant reported failure category, but the log does not identify its underlying cause. The 15 memory-gate waits totaled 6 seconds at that sample.

Degradation is registered as `g1-m21-603` for fleet diagnosis. Native inference remains active.
