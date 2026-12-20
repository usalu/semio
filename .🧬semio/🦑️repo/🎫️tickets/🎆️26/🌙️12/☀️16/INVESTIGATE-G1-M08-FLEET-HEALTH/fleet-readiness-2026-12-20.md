# Fleet Readiness on G1 M08

The hostname is already semio-g1-m08. The replica daemon is running with synchronization enabled and the store reachable. At inspection it reported 747 queued incoming files and 1,099 retained overwritten files in .cache/f/lost; conflicts include historical retained versions, with at least one entry marked unretrievable. No join, rebaseline, conflict acknowledgement, restoration, or cleanup was attempted. A replica verify did not complete and was cancelled.

The latest readiness record reports native stage 1/6 and no compatible darwin-arm64 green generation after promotion failed. A repo command reported promotion process 42261 in flight, using snapshot d3f4db4ba08a. The process owner, completion and precise incompatible contracts remain unverified. A fleet store query initially timed out; a subsequent readiness query and local mesh status answered. Capacity status showed several jobs and waiters, including an older sealed capacity reader seeing newer grant records.

No readiness fix or test was completed. Investigate the promotion holder and its progress, compare green receipt contracts with the live tree, and make the readiness install wait for busy promotion with cancellation and tests. Then verify replica convergence, inspect retained conflicts without overwriting live files, and repeat why-not-ready until registered.
