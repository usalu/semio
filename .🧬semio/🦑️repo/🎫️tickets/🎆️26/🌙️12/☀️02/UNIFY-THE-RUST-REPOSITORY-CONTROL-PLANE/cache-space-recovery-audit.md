# Cache space recovery

The repository volume reported 7,196,336,128 bytes free before collection and 7,744,004,096 bytes after. Those snapshots include concurrent activity; neither GC reported a removal, so the 547,667,968 byte difference is not attributed to this collection. The active MCP release build held the native toolchain and fixed image shared leases.

`repo cache gc --area=scratch` completed successfully: 0 entries removed and 0 bytes freed; 354.09 MiB was kept by holders or owners in its quota report. `repo cache gc --area=command-store,boot-recovery` also completed successfully: 0 entries removed and 0 bytes freed. The owner declined quota tightening for both areas because volume access times do not advance reliably and active use cannot be inferred. Its normal protections include live leases, queues and recent use. Source-snapshot areas were excluded from collection. A broader dry run was cancelled during source snapshot scanning and did not produce a candidate result.

The ledger estimates 15.45 GiB across over-quota partitions, not a proven safely reclaimable amount. The Go subject was not resubmitted: current free space remains below the 12 GiB floor observed during its prior normal run, while the release build is active. Its previous run stopped before generated host compilation; no test result is claimed.
