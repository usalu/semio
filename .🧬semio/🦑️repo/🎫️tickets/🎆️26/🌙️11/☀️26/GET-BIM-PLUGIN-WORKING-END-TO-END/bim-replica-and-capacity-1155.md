# BIM Replica and Capacity Check

December 13, 2026, 11:55 UTC

g1-m15 is receiving again. The native replica daemon is running after a handover and the read-only status reports `converged` with no queued convergence items. The coordinator's explicit g1-server retirement remains in effect for local publishing while the stale-base write guard awaits verification. The local worker heartbeat is visible, but its readiness record is about 60 hours old. Fleet counts show zero ready, 15 silent and one working worker. These are separate signals. The incoming convergence report does not authorize publishing.

The exact private source cut contains 216 ordered deltas across 299 changed and 532 composed paths. The most recent check parsed one Rust postimage and reused 930 receipts in 0.81 seconds. It preserves both held acceptance cuts and four divergent live preimages. [Private source index](🗑️generated/bim-canonical-1153.json)

The local capacity gate had 246 MiB reachable against 1,664 MiB for Cargo. The Mac had 31,330 MiB of swap in use, ten cores and no running build grants or queued build requests. The heaviest visible processes during two samples were the system filesystem event service (about 3.0–4.0 GiB RSS) and the replica handover (about 1.3–1.7 GiB RSS). Both were active. The samples found no stopped Cargo tree or identifiable orphan large enough to recover the build slot. Neither active process was signaled. Current RSS samples establish pressure contributors, independent of the historical recursive Cargo incident. The replica reports approximately 24 GB free for its own reserve and the artifact cache's larger policy reserve is still short by about 5 GB.

The handover work should be included in machine-wide admission accounting, and the coordinator should publish a readiness record after the receive and stale-base guard checks. The filesystem event volume warrants separate measurement. Track watched roots, ignored-path event rate, queue lag, apply throughput and process footprint during handover. Use bounded incremental scans, filter generated and tool-owned caches at the earliest supported layer, and attribute event backlog at the process boundary. Recent status recorded 100 apply latency samples with a 1.46-second median and 6.54-second p95. That gives the replica team a baseline to test changes without discarding local events.

[Implementation and development-speed report](bim-progress-capacity-and-development-speed-1146.md) · [Historical memory incident](codex-fleet-memory-incident.md)
