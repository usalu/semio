# G1 M08 Recovery, 20 December

At 15:27 the local replica and readiness records were stale for hours, and the original daemon and readiness processes were absent. Fleet store directory reads timed out locally even though NFS NULL requests answered. The mesh gate on g1-server and replica status on g1-m01, m12 and m16 answered. No remount, join, rebaseline, or conflict acknowledgement was initiated by this investigation.

The provisioned launcher waited for its bounded cache image attachment, then started the replica with native source 8c3af72fb2f5. The daemon became live and its sidecars started. The last replica status reported 61,605 pending incoming paths and 1,214 overwritten files kept under .cache/f/lost; these require continued preservation and convergence verification. A rebaseline marker existed before this investigation, attributed to mesh-gate.

The native setup log from 10:02 reports successful installation and publication. Current readiness is not proven. During catch-up the agent observed a test-rust policy/schema mismatch, then its fallback e12fe868c00a failed because a fixture path is absent, causing ready, agent, pool and graph roles to restart. The current live test-rust policy validated against its schema at 15:35. Recheck the live import and fallback after the replica has applied the backlog. Do not copy old retained content over live paths.
