# Native Stdio Reached Compilation

The exact native Cargo request `20261210T002526727Z-25171-4d5ner` transitioned from Warden waiting to real compilation. Inspection `20261210T010810427Z-62495-7h1179` verified native repo PID 25171 owned Cargo PID 55574. Both command lines include the exact Stdio package and the `ifc_round_trip` and `registered_surfaces` test targets. Cargo's observed output lists framework units actually compiling, including replication history, presence and frames. No test result or capture had arrived at this point. This is the ordinary native Cargo route, separate from registered test-file worker ingress.

The browser remained on its held cut and reached 857 completed units, with one active local compiler. Its publication watcher remained live and no final browser result had been observed. Native House stayed live in the separate queue.

The user-visible capacity improvement followed removal of the earlier stalled background MCP refresh, which left both used servers alive. [Scoped cancellation evidence](bim-mcp-refresh-queue-0105.md)

## Concurrent Compilation And Pressure

Inspection `20261210T010850055Z-64632-mij279` confirmed that all four BIM pins in the live checkout still matched exact preflight digests, while browser and Stdio compilation were active. The native command consumes the live workspace. Point-in-time hashes alone do not prove which bytes the compiler read; the final capture and actual units must establish stronger provenance before claiming cut equivalence.

The independent Warden sample `20261210T010902130Z-65189-tdq401` was fresh and in enforce mode, reported normal pressure, 6,717 MB available, about 1,840 MB swap and zero swap-out. This is measured simultaneous activity. It is not proof of future protection under every workload.

At `20261210T010951384Z-67675-tbkxqm` the browser compiler reported 874 completed units and the exact native Stdio compilation remained live. Native House was still queued and the browser publication watcher had no smoke verdict.
