# Hub Fleet Capacity Audit — December 5

## Hub placement

The active Hub on cut f8430e3da617 was still compiling in lane q369692. Its log records three fleet-cache restore phase rows with counts 60, 4 and 221, demonstrating fleet cache use in this launch. The lane-specific offload event log had no entries after supervisor start at 1796428454344; therefore this audit cannot establish that this launch executed any compiler unit remotely. Fleet-wide historical counters do not establish attribution to the current run. At the sampled point the log had 2,051 Cargo artifact messages (129 fresh, 1,922 not fresh); messages do not establish final completion.

## Concurrent work and speed

The local capacity snapshot at 1796438386141 reported 2,766 MB available, warn pressure, 37,041 MB swap used, 135.78 MB/s swap-out, load 4.96 across 10 cores, and calculated headroom -4,643 MB. Existing waiters were refused admission because of swap. A Hub log unit was held by Warden for 97 seconds before a solo admission check. The strongest measured immediate speed constraint is memory and active swapping rather than CPU availability: avoid adding local builds or tests while the current Hub and collector continue. This is a sampled observation, not an equal-cut benchmark or proof of a quantified speedup.

The fleet machine report listed g1-m02 and g1-m15 as idle, normal pressure and two 1,536 MB unit slots each. These are candidate machines only: worker capability, managed Rust verification, source-cut availability, test budget and scheduler admission remain independent checks. The separate worker status reader timed out and returned an incomplete snapshot, so its ready counts must not be used as proof. A typed pinned fleet test can be considered after those gates pass; no remote operation was dispatched in this audit.

Evidence: repo fleet status sections offload, workers, fleet and runs; repo capacity status; the current Hub log and lane offload event records. No Hub, collector, test or production state was changed.
