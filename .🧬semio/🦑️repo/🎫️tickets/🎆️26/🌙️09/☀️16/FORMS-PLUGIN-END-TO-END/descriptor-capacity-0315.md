# Descriptor capacity at 03:15 UTC

The live descriptor owner waits for 3,328 MB growth on its 768 MB grant for the estimated 4,096 MB unit. Its own log says it queues while the unit fits this host, not that it has been refused or offloaded (`20261227T031514199Z-97808-etgcdh`).

A capacity sample reported memory as the binding constraint, headroom −3,613 MB, floor 2,457 MB, and 3,911 MB unrealized reservations. The graph-plan grant reserved 4,626 MB; live lease telemetry showed its child actively progressing through graph facts. NodeGraph and descriptor each held their 768 MB parent grant; several MCP service grants remained marked serving. `idleGrants` was empty, so this sample did not prove an own orphan or a safely releasable retained reservation. Disk was also hard at 9.42 GB free against a 14.50 GB floor. These values are transient.

No supported lower-peak release alternative was established. The previously inventoried prototype emitter fails current-source freshness. No process or reservation was changed.
