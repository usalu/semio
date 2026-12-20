# Concurrent MCP Staging Capacity

At the read-only sample, four separate `root:dev mcp stdio` processes 73989, 73995, 74003 and 74008 were live children of four distinct live `repo` parents. Each had a 1,024 MB interactive-service reservation and a separate child queued for `stage:catalog`. These observations do not establish that any is a detached zombie or that its owner no longer needs it.

The MCP binary preparation path uses an identity-keyed `runMcpPreparationFlightV1`. The configured-catalog path is separate: `tryStageMcpCatalogV1` invokes `runPlaygroundStageV1("catalog")`, which spawns its own stage child with a root capacity grant before executing catalog work. The sample shows four independent catalog requests queued, not a single request coalesced before capacity admission.

Two distinct tooling freshness checks had separate 256 MB reservations and were waiting to grow to 2,048 MB: PID 79408 belongs to the held Note `repo run workspace:components … describe` door, and PID 81488 to `repo run repo-mcp:install`. MCP staging PID 46736 was behind them in the queue. The held Note log continued reporting the first growth wait; absence of its earlier wrapper PID alone does not establish termination. The source group-refresh worker uses a single-flight claim for its own background group, but the live queue is evidence that these separate doors have not coalesced their initial reservations.

No supported immediate capacity release preserving all live owners was established. The existing managed queue, normal completion and warden remain the demonstrated path. No process, reservation, receipt or source was changed.
