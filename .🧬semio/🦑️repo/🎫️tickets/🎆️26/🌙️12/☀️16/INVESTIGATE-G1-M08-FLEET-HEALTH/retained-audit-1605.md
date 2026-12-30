# Retained File Audit, 16:05

Read every `.cache/f/lost/*/.lost.json` present at the start of this check, then read the file named by each record and recomputed its SHA-256. All 124 metadata-backed files checked matched their recorded digest; none was unreadable or mismatched. Files and records can change while the replica runs.

This covers only those 124 metadata-backed entries, not all 1,298 retained files reported by replica status, historical journal blobs, or the whole local worktree. No records were acknowledged, moved, or removed. Further audit and convergence verification remain required.

The bounded conflicts ledger also named 592 retained paths. Of those, a preliminary local-path check found 25 matching the losing digest, 564 unavailable at the recorded path and three with different bytes. For the three differing paths, the expected fleet blobs were subsequently read and their SHA-256 values verified, so those three versions remain available in the store. A broader script, audit-conflicts.py, was queued under a 256 MiB managed grant to verify the remaining referenced store blobs. The missing local path alone is not proof of missing content.

At 16:14 a bounded read-only sample checked the first ten conflict records whose recorded local kept path was absent. All ten expected content-addressed fleet blobs were readable and matched their SHA-256 digests. This sample does not establish availability of the other records; the full audit remains queued.

At 16:15 a second bounded sample, positions 10–19 among the then-current missing kept paths, found ten expected fleet blobs and verified each digest. The ledger may change between samples, so the two samples are not a complete or necessarily distinct inventory.


At 18:18 the five most recently modified metadata-backed retained entries were read and their contents matched their recorded SHA-256 digests, including a resilience schema and a retained-command Rust file. This is a sample, not proof covering the full retained inventory.


At 18:32 the managed inventory completed successfully: 1,207 retained regular files were hashed with no read failures or observed changes during each read. A separate fresh check found all 157 current metadata-backed entries matching their recorded SHA-256. The remaining legacy files have computed baseline hashes but no metadata expectation in this check. See `retained-inventory.md`; this still does not establish that the bounded conflict ledger contains every earlier version or that inaccessible historical digests exist elsewhere.


At 19:07 the replica reported 1,374 lost entries, up from 1,364; its incoming queue was 76,068 and sync remained on. A read-only check of the twelve most recently modified metadata-backed retained files found every checked file matched its recorded SHA-256. This is a sample, not a fresh complete inventory; repeat the full audit after convergence.
