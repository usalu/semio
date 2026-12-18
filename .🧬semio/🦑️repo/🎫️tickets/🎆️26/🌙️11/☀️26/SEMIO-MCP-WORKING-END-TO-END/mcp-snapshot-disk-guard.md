# Snapshot Disk Guard

The host-capacity disk owner now exposes `createSnapshotDiskGuardV1(workspace, base, refuse, ports?)`. It carries the existing matrix capture policy: workspace and destination volume headroom, in-flight bytes, inode floors, periodic remeasurement and the enforcing host hard state. The matrix wrapper delegates to it and maps the two refusal kinds to its existing diagnostic keys and path context.

A neutral fixture compares volume and pending-byte decisions with SQLite. The focused managed run also covers remeasurement, released pending bytes, host hard state and the actual checkout snapshot refusing a copy before publication: three tests, 15 assertions passed. The unrelated Process matrix source/schema drift remains outside this extraction; the MCP launcher has not yet been wired to this guard by this task.
