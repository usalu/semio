# Why compiled units do not come back from the unit store (23 December, read-only)

## Where the units are
- The unit store is `.cache/b/r/m/u/{e,r}` on the compiler partition, not in a lane image. Its objects live in the host store `~/.cache/semio/cas` on the data volume.
- The only holder record is `unit-cache-d7af401923b88298`, root `.cache/b/r/m/u` (`~/.cache/semio/cas/v1/h/`). Lanes are not holders, so a detached lane removes no protection.

## What removes them
The host store guard (`build/cas`), not the lane reclaim. `.cache/b/r/m/u/y/evictions.jsonl`, reason `capacity`:

| Time | Role | Freed |
|---|---|---|
| 06:33 | guard-admission | 4.95 GB |
| 08:35 | guard-admission | 16.27 GB |
| 12:36 | guard-admission | 16.46 GB (516 units) |

50.6 GB since midnight, in a store that holds at most about 21 GB.

## Why
- `partition-high` compares the whole data volume with the hard reserve of role `cache-host` (`reserveFloorBytes` 24 GiB). With 11 GB free the need is about 16 GB, more than everything unprotected.
- A holder keeps a floor of `holderProtectedShare * cap / holders`, and the cap shrinks with free space (12.9 GB, then 5.9 GB).
- The second protection (used in the last 24 h, up to 20 GiB) is set to 0 bytes as soon as less than 3 GiB is spare above the hard watermark (`collector`, `recent.keepBytes`). That is why the runs at 12:21 and 12:23 freed nothing and the run at 12:36 emptied the store down to the floor (4.4 GB).

So on this disk every admission under the reserve throws away the units of the current build. The next build compiles them again; units whose extern bytes changed (`differs in extern:serde`) cascade to all dependants. Whether a recompiled `serde_core` is byte-identical to the evicted one was not proven (`proc_macro2` was, across 8 entries).

## Fix options (not patched; a policy decision)
1. Keep the recent protection under pressure with a smaller budget (for example the units of the last 2 h, up to 8 GiB) instead of 0.
2. Lower the reserve of `cache-host` on a machine that is also the builder: 24 GiB on a 228 GB disk that carries the images is rarely met.
3. Free disk elsewhere (old frozen trees, `.cache/b/d` offline compaction) so the watermark is not reached.
