# Descriptor graph-slot capacity triage

The read-only repo lease sample showed slice worker PID 92793 under host PID 55344 holding exclusive `build-graph-state:.../.cache/b/g/m:scope:2950` and shared `repository-graph-facts:...:shard:55`. The repository reported that worker progressing, with four seconds since progress at the sample. The lease status reported no wait-for cycles and no lease waiters. This supports an occupied active graph worker rather than establishing an orphan; no supported recovery action is justified by this snapshot. The descriptor run's waiting-for-worker-slot state is distinct from a lease deadlock. Fleet status remains unavailable, so no remote placement conclusion follows.

Capacity status showed soft disk pressure and about 17.4 GB free at its sample. Separate MCP Cargo work held compiler capacity and image leases; these are not evidence that the graph slice is orphaned. Nothing was terminated or collected. Recheck supported status as work advances.
