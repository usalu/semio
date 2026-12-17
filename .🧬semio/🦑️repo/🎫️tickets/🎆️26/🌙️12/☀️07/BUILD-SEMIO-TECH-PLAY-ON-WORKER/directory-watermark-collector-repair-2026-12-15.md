# Directory Watermark and Collector Repair

The real disk watermark retained imports and callbacks for removed image shards and sparse images, although its current policy and controller no longer define those inputs. It now measures the host and workspace partitions directly with the existing byte and inode providers, preserving the watermark, override, reclaim and controller policies. The removed CAS measured-path helper was replaced with the existing nearest-path free-space read, as in the directory-backed baseline.

The cache-gc command now uses the directory shared-read interface and no longer imports or runs deleted image rotation, shard, refresh or orphan-image maintenance. Generic ledger collection, dependency generation collection, task-cache routes, tool-pin verification and the unscoped orphan-state sweep remain; the latter uses the current orphan-state reporter. No active store or GC operation was touched.

Guarded Bun run `20261216T042610606Z-51217-5loyby` reached 30 passing watermark tests and found one stale fixture whose hard-reclaim request omitted its required `scope`; the fixture now supplies `host`. Run `20261216T042630910Z-51500-z4xdhy` then passed 33 tests and 463 assertions across watermark and linked-user reset fixtures, including an independent Python oracle. Pure scoped-orphan run `20261216T042646149Z-51820-jybsyl` passed one test and 10 assertions against SQLite. These tests did not run real GC or validate live directory retirement.

Changed `🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts`, its `🧪️tests/🟦️.ts`, and `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`. The reset repair is recorded separately in [directory-reset-image-removal-2026-12-15.md](directory-reset-image-removal-2026-12-15.md).

The replica later restored the image-backed collector. Reconciled it again with directory shared reads and the current scoped orphan-state sweep; all statically declared relative imports resolve. No live GC was run.
