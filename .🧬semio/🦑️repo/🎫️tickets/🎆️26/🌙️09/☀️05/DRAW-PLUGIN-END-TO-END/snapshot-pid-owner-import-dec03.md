# Snapshot Lease PID Import Recovery

A live repository startup failed before a light Bun log read because the source snapshot lease imported a PID-existence module that had moved. The lease now resolves `processPidExistsV1` from the shared process identity entry alongside its other process identity functions. No snapshot ownership, process identity or signaling behavior changed.

The new import passed the ordinary `repo tools exec --light bun` startup. A separate smoke imported the production lease module and verified that `snapshotAliveV1` returned true for its own PID and false for invalid PIDs 0 and −1. A focused `git diff --check` exited zero. All four managed Draw sessions remained live across the startup recovery. At the latest sample the deferred redo run had reached 201 compilation announcements.
