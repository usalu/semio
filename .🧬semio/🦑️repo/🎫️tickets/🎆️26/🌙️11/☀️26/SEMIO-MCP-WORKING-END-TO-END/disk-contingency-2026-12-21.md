# Disk contingency preflight

Read-only inspection found no concrete safe multi-GiB deletion candidate. This ticket’s entire `🗑️generated` tree occupies approximately 606 MiB, including evidence and active outputs, so its total is below the requested GiB scale. No item was removed.

The shallow `repo cache status` ledger reported no retired roots. The mounted Rust image had 23,564,480,512 host-allocated bytes and 14,555,938,816 used bytes, reporting 9,008,541,696 reclaimable image bytes. This is image accounting, not evidence that the image can be compacted while the native compiler and held Note lane are active. The machine’s eviction-demand values are budget accounting, not a list of safe idle units. Preserve the active and held lanes and current dependencies.

`repo cache gc --dry-run --area=playwright,compile-cache-rust,scratch --reclaim=2GiB --json` completed: the only proposed removal was a zero-byte scratch entry; a 66,797,568-byte scratch entry was held, Playwright had 600,064,000 bytes retained, and the compile cache offered no removals. The collector therefore did not establish a useful reclaim from those areas. Dry-run performed no collection. Its normal launcher independently started background implementation promotion PID 23595 due to live source changes; that side effect was not a requested build and was not interrupted. The status/plan are snapshots and must not be used as deletion authorization after state changes.

## Install ownership check

Read-only `ps` showed `repo-mcp:install` PID 23534 descends from 23533, 10065, 10055, 9958, and ready-sidecar wrapper PID 9946. The wrapper explicitly launched `repo run repo-mcp:install` at 00:15:53 UTC, more than five minutes before the dry-run at 00:21:03 UTC. It is not a descendant or optional consequence of that dry-run. The distinct promotion PID 23595 started at 00:21:05 UTC and was observed reparented to PID 1; the collector launcher identified it as background promotion. No process was stopped or altered.

## Rust volume custody observation

At 00:51 UTC `.cache/b/r/m` resolved to the host filesystem and neither `u/l/pcc1fbd` nor `u/l/qf3ff80` was reachable. The backing `.cache/b/r/fixed.dmg` remained present with 25,768,796,160 logical bytes; `hdiutil info` showed it attached as disk12 / APFS disk13s1 with no mount point, and `diskutil info` reported volume `semio`, Mounted: No, with 11.1 GB container free. The held checkout `/Users/ueli/.l/3f08/c/8c2be282d07d` remained present. These facts do not establish that either lane was removed from the image.

The underlying host mountpoint acquired `u/ballast`, `fill.jsonl`, `retention.jsonl`, and related paths at 00:51 UTC. The authored mounted-image recovery has a custody-bound remounting API, but the inspected boot relocation check requires the detached original mount directory to be empty. No public mount/repair command or safe handling of this host-side content was established; no remount, deletion, or reset was attempted.

The warden’s `disk-watermark.reclaim.log` records repeated soft-pressure cache collections and says at 00:41:48 and 00:46:56 that the compiler image was not mounted and it left the cargo store. Similar messages appear before our 00:21 status that observed the Rust image mounted; these messages do not prove the actual unmount time or actor. No authenticated unmount receipt was identified. The direct Semio graph ended with `Exact bounded persistent Native mounted association required` before its target.
