# Rust Image Lease Recovery

On macOS the first-party planned shard growth takes an exclusive nonwaiting image lease and checks live holders before detach/resize; a held image returns `wait` without changing the mount. The signed shared lease therefore prevents safe growth until every holder settles. Linux online growth is a separate platform path and does not apply here.

The managed native owner is `repo cache gc --area=cargo-unit-hashes --store=<absolute unit root> --dry-run --bytes --reclaim=8589934592`; its internal flags require decimal bytes, despite public help omitting `--store` and `--bytes`. A read-only dry run of the verified ticket binary against `.cache/b/r/m/u` planned 449 stale unit hashes in lane p05eb6, 2,149,163,008 bytes, while keeping 8,105 and reporting zero held. That command used an 8GiB suffix that the native parser ignored; the stale stage itself still ran and produced the stated result. Fresh remeasurement is essential before action.

The native planner keeps leased, recent, latest-build, newest-kind, and dependency-closure units; it snapshots lane claims/restart holds, holds profile compiler locks through work, and rechecks each unit lock before removal. Whole-lane collection takes its own lane claim and rechecks liveness and restart holds. It is unsafe to manually remove paths based on a dry run: use only the managed owner after a fresh check.

Read-only statvfs at 19:49 UTC measured the unit root, p05eb6, and the failed pdd53c lane on the same device 16777263, total 32,211,206,144 bytes, free 2,201,018,368 bytes. A prior compile saw 28.7 MiB free, so this is a changing observation, not an available-space guarantee. No destructive operation was performed in this audit.

A later numeric-demand dry run found no stale hashes (6,262 kept, zero held) and planned three idle lane removals; its `bytes=0` does not quantify those whole lanes. The parallel physical audit observed that p05eb6 had disappeared following managed collection and the same image had approximately 9,215 MiB free. The earlier stale-unit estimate is obsolete.
