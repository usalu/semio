# Disk reclaim observation

Read-only `repo cache status` reports no retired roots. The products image has 3.20 GB used of 5.37 GB; the budget model estimates 2.28 GB eviction, but does not identify stale unleased objects and this area includes release products. The loose store estimates 1.38 GB evictable and 599 MB blocked, without identifying safe objects in the partial ledger. Recorded compile cache is 130 MB; Playwright is 1.22 GB and needed for browser smoke. None is established stale or safe to remove during the active producer. No cleanup was performed.

## Compiler-specific dry run

`repo cache status --area=unit-cache,cargo-store` reported both present but size unknown. `repo cache gc --area=unit-cache,cargo-store --dry-run --json`, run `20270101T081025452Z-18570-cj9mfr`, reported zero stale unit hashes, zero incremental sessions and zero of one compiler lane removable. Lane `pec82a3` was in use or compiler-locked and retained; no superseded published outputs were found. This is a policy-plan result, not evidence that the cache is empty. No compiler cache cleanup was performed.

## Release 22485 follow-up

Scoped cache status lists no retired roots; compiler store sizes are unknown and the source-snapshot zero is an old recorded value, not evidence that snapshots are empty. The prior supported compiler dry run found zero eligible lanes, with an active lane held. The release log subsequently emitted store-space and futures artifacts and requested 547 MB growth for `semio_os_store_member_open_store`, short 1181 MB at that sample. Capacity status showed 4910 MB available and -183 MB admission headroom, with no deadlocks. No measurable safe reclamation or memory relief was established without affecting active work.
