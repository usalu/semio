# Live repo launcher recovery

## Snapshot door health-gate import

The live `repo tools exec` entry failed at module loading because the snapshot door imported `snapshotEditHealthScopeV1`, which the live frozen-source module did not export. The current edit-health waiter also had no scope field in its contract. The same managed Cargo process remained live on its pinned tool generation.

A sealed launcher handled read-only inspection until the live caller was repaired. The snapshot door now calls its existing edit-health waiter with the arguments that waiter accepts. This retains the real health wait before capture and the child-process wait marker.

The live launcher returned Python 3.14.4 through the managed tool entry again. The two focused snapshot-door tests passed, including validation that root capture waits for edit health and the child inherits the wait marker.
