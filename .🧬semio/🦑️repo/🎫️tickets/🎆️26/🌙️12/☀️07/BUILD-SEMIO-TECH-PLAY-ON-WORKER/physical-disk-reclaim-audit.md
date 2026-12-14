# Physical Disk Reclaim Audit

At about 20:00 UTC, `statvfs` of the checkout reported 22,142,230,528 host-available bytes. No live image, snapshot or process was changed. The read-only repo cache-status request did not complete during the audit.

The repository-owned `collectSealedStoreV1` in `🏛️sealed/📤️promotion/🟦️.ts:224` collects old implementation snapshots and receipts, protecting each current/previous pointer, live staged digests and current/previous/pinned partition group roots under partition custody. It runs after sealed promotion or commit; this audit found no standalone read-only preview or narrowly targeted command. It is not safe to manually delete a non-current digest, because an active group or stage can still pin it.

A conservative shallow read of the implementation store and read-only partition SQLite treated every one of 21 pin records and every stage record as live, protected all current/previous group roots and pointers, and applied the declared ten-minute quiet time. It found 18 potentially collectable snapshot/receipt files accounting for 493,461,504 `st_blocks` bytes (~471 MiB); this is an upper bound because APFS sharing and changing custody can reduce actual space returned. The real collector must recheck under its own custody and can disagree. Do not trigger promotion while the pinned Play is running solely to collect these. The physical count of non-current files without custody checks is not a safe yield.

The `compile-health` snapshot receipt names 191,929 copied files, and no corresponding lock or readers directory was observed during this point-in-time inspection. Its physical yield is unknown without a deep walk and APFS sharing checks, and no safe owner retirement command was established, so it is not an actionable deletion candidate. The active source lane and graph lease were not touched.

Shallow stat of 2,699 `.cache/f/runs/*/output.log` files showed 482,672,640 allocated bytes in aggregate, not a sufficient multi-GiB recovery; no automated owner or per-run custody was established. No deletion or deep walk was performed.
