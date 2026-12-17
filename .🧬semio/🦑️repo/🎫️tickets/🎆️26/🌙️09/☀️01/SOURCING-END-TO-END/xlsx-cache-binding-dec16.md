# XLSX singleton cache method binding

The ordinary Hub build `20261216T041306104Z-85136-6k60w9` ended with Rust E0599 after publishing 1,643 units and restoring 130 locally. Its immutable source cut `b06c17e0c480` calls `ScalarCacheRows::has_unpublished_storage`, but the cache owner exposes `has_pending_storage`. The latter reports whether the owner still holds its row vector or error string. The caller now invokes that existing method, keeping the paid storage and retirement logic intact.

Focused reproduction `20261216T095201315Z-27198-hh9i4u` compiled the exact method bodies extracted from both the old cut and the worktree in the same sibling visibility arrangement. The old cut reproduced E0599, and the repaired worktree agreed with SQLite in five neutral cases covering absent cache, empty cache, rows, error and both. This verifies binding and the storage predicate. The warm Hub build provides the full crate and application verdict.

The old owner and listener were absent before starting the sole ordinary current-source Hub retry `20261216T095120401Z-26557-slb1hr`. It keeps the previously published Cargo unit cache, recaptures source with the repaired caller and uses the updated bounded readiness renewal. No live handoff or concurrent Hub owner was started.
