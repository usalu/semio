# Disk Pressure on the Data Volume (2026-12-08)

## Numbers
- Before: 228 GiB volume, 2.0 GiB free (99-100%). After: about 25 GiB free (88%).
- Worktree outside `.cache` is small: `.🧬semio` 10 GB (mostly logs and tickets), the rest negligible. No stray `target`, `.nx` or `node_modules` is large.
- The pressure was the cache images: rust 50.9 GB on disk (fixed.dmg is 103 GB apparent, 96 GiB filesystem), dependencies 14.9 GB, products 11.1 GB, graph 2.8 GB, tools 2.7 GB.
- Inside the rust image 46 GiB were used, of which 41.9 GB were two Cargo target lanes under `u/l`: `p73266` (22.7 GB) and `p7da2a` (19.2 GB).

## Action
- Removed `.cache/b/r/m/u/l/p73266`: no `lane.json`, no open files (`lsof +D` empty), no compiler running, created 13:18 by an aborted build. Regenerable target output.
- Kept `p7da2a` (has `lane.json`, used 13:37, crate `semio-os-mcp-workspace`; may belong to another agent).
- Host space came back immediately (about 23 GiB): the image is deleted-block-trimmed, so freeing files inside it returns host blocks while the volume has room.

## Root cause
1. `repo cache gc --reclaim` works on the host level only by unmapping image blocks, and macOS only unmaps containers up to 32 GiB. Images of 96 GiB (rust) and 36 GiB (dependencies) are over that limit, so the gc claims blocks cannot be returned (`compiler-active` additionally blocks the rust image).
2. The rust image is one fixed 96 GiB sparse file. Per-lane Cargo target directories (`u/l/p*`, 15-23 GB each, one per crate set and workspace) live inside the main image, not in shards. `shards.jsonl` and the `image-shards` module exist (shards of 8 and 16 GiB, e.g. `cargo`, `components`, `sealed`), but only those named roots are sharded; the lane directories under `u/l` are not, so they grow the main image. Two lanes plus 3 GB `b/p`, `nx`, `published` fill 46 GiB, and a sparse file never shrinks on the host once written.
3. Orphan lanes (no `lane.json`) are not reaped: `p73266` survived with 22 GB because gc only collects units with a lease/stamp.
4. Budget mismatch: the machine budget is 40 GiB by default, yet the rust image is declared 96 GiB and `unit-cache` 24 GiB, `cargo-store` 64 GiB. Declared sizes exceed the budget and the physical disk (228 GiB with other consumers).

## Recommendation (clean long term)
- Shard the rust image at 32 GiB at most (better 16 GiB per shard as already configured): every lane `u/l/<id>` becomes its own shard image, so gc can unmap, compact or delete a whole shard without touching others. Never create an image above the 32 GiB unmap limit; recreate the 96 GiB rust image and the 36 GiB dependencies image at planned sizes (the status already says `recreate pending`).
- Cap lanes: at most N target lanes per workspace, evict oldest by `usedMs`, and reap lane directories without `lane.json` after a short grace.
- Make `repo cargo`'s 8 GiB free-space gate trigger a lane eviction (oldest unlocked lane) before refusing, so tests are not blocked.
- Declare the rust image size from the machine budget (so declared sum <= budget) and warn in `repo cache status` when an image exceeds 32 GiB.
