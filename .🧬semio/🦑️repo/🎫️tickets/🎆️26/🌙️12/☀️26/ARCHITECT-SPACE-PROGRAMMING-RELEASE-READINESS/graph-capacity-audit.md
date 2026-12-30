# Graph and native capacity audit

At 2026-12-27 01:10 UTC, `repo capacity status --json --summary` reported 3,751 MB available, a 2,457 MB floor, -2,008 MB admission headroom, 13 grants, seven waiters, and warden danger. Disk had 18,993,954,816 bytes free (soft), so disk collection does not establish a memory-admission remedy.

`repo leases status --json` showed graph-plan PID 226 holding a 1,299 MB reservation and 993 MB observed; its graph worker PID 16839 held the graph state and was progressing, with no lease waiters or cycles. The release coordinator child PID 28130 awaited a 640 MB run grant with queue-order as its reason. Other pending command/cargo requests require memory and earlier queue positions. The status identifies no stale grant or safe reclaim; stopping interactive services or graph work would affect other live work and is outside this audit.

The supported graph policy `current` reads a sealed graph without rebuilding, but this alone does not establish that it matches the exact source cohort required by the already queued release. There is no evidence here of a safe way to redirect an already running planner to another generation. Keep the existing admitted graph work and queues; reassess after completion or a fresh admission sample.
