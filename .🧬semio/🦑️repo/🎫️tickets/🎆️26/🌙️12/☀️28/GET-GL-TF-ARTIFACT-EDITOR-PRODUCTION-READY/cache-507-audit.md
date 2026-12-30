# Fleet cache 507

The fleet content store refused a native-test upload with HTTP 507 at 27.77 GiB free against its 27.79 GiB hard reserve. The store held 0.89 GiB of its 1 GiB cap, including 0.72 GiB of transient inputs and a 0.05 GiB live pin. The upload had not reached the selected worker, g1-m21.

The scheduler reported its cache at the hub address. A scoped `repo fleet collect g1-server --what=content-store-unreferenced --dry-run` saw the same PID 14677 as the HTTP 507 live pin and confirmed the cache host. The owner reported an active guard-sweep lock with a heartbeat age of 361 ms and refused concurrent collection. The filesystem mount was absent from the diagnostics. The local 512 MiB reclaim preview found 122,880 bytes eligible in a ledger and no image space to return. No reclaim was run.

The local and matched-worker native retries remain governed by their respective host admission limits. The local leaked-process preview received no collector result.
