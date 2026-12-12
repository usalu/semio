# MCP Installer at 02:14 UTC

The local capacity sample has `repo-mcp:install` grant `pRK-lL0tcML-4WJHBrLWoA`, PID 49937, 2,048 MiB reserved and 1,336 MiB observed, session default. The process is in PGID 38090 and has a multi-process Bun descendant tree with a newly running Cargo PID 52633 in its own PGID. This is active work, unlike the two previously canceled queued bootstraps with no compiler or server; the initiating group ownership was not established. No safe cancellation scope is demonstrated.

Existing server processes 3109 and 81706 remain children of their respective clients 17272 and 80949, as in the earlier contention notes. Their existence does not prove a successful current request. No process was signaled, and no server was restarted.
