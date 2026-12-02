# 📊 Disk Headroom Audit (2026-11-30)

- Free space measured by statfs: 44.82 GiB.
- Prior ticket route and overlay janitor reviewed. The only four-character overlay under ~/.l is 3f08, the live checkout base. No orphan overlay identified.
- .cache/s has three snapshot directories and .holders; preserved because the build may hold them.
- Cache status estimates 2.59 GiB dependency image, 325 MiB products image and 1.16 GiB rust image reclaimable at host level, but idle collection proposes retiring the dependency image whole. This was cancelled to protect the active build.
- .cache/deploy/site-20261125T134801Z.tar.gz occupies 597,467,136 allocated bytes; its ownership and retention are unverified, so it was preserved. .cache/ts-art occupies 4,259,840 allocated bytes; ownership is unverified. Empty native artifact directories have no blocks.
- Closed-ticket generated-output purge dry run found zero eligible paths. No files deleted.

## Admission and Shards

- Component-pass admission computes need as max(largest batch, ceil(total planned batch bytes × plan share)) less credited image slack; shortfall is max(0, need + reserve − host free). Before refusing it asks the cache collector to recover the measured shortfall, then remeasures. The historical 45.43 GiB plan is not necessarily the current threshold.
- The 12 rust lane shard images are recorded as born in the ledger and all show writes within the last hour. The largest, p60e6ce, has 5,794,734,080 allocated bytes. None was removed.
- No supported compact release mode was identified. The guard was not modified.
