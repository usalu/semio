# Archive recovery and refresh

UI refresh formerly captured the document port before entering the actor queue. The port could be unbound or replaced before that queued turn produced backbone effects. Each serialized refresh turn now acquires the current port lease and routes its own effects before releasing the lease. A browser run after this change reported no console or notice faults in corrupt-archive recovery.

The remaining first-edit stale fault can race the failed reopen cleanup: boot released the document load gate before closing the failed attachment, and close initiated retirement asynchronously. Boot now closes the failed attachment and waits for its attachment lane to retire before releasing queued edits. A regression test holds retirement open and checks the gate remains held. The latest corrupt-archive browser journey passed all six checks with no console or notice faults after this change. The focused boot unit-test request also timed out at the MCP 300-second deadline.

The attempted ShellHost refresh-gating workaround was removed. Focused test-file requests for the earlier refresh helper and the port lease test timed out at the MCP 300-second deadline.
