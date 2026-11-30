not ready: measurement lane, nothing staged (no product code changed)

# Result H320: host disk 138 -> 74 GiB (19:33 -> 21:55)
## Measurements (Data volume, 21:58-22:19)
- Data volume used 788 GiB, free 74 -> 71.3 (22:04) -> 73.9 GiB (22:19, after relief). ~/.cache total 338 GiB (du -x).
- GROWER 1 (the store itself): host CAS ~/.cache/semio/cas/v1 80.4 GiB (22:04); census 22:09: pinned 76.0 GiB (119k objects), of which holder `remote-cache-live-23443` (the cache server pid 23443) pins 78.3 GiB / 120k objects; unit-cache held 3.8 GiB; unreferenced only 72 MiB after my `repo cache cas gc --unreferenced` (22:1x: 4,478 objects, 5.15 GiB freed, 0 held evicted). So the 507 "store holds 76.9 of 74.5 GiB cap" is pinned-by-server data: CAS gc cannot free it; only `repo remote-cache gc` (started by coordinator) can. Intake ~+1.1 GiB per 6 min (~11 GiB/h) while uncollected.
- Why the server's own collection does not hold the cap: the cap follows host free space (shrinks as anything else eats disk), and the server pins every object it stores (no unreferenced class) so only its own eviction pass bounds it; cap went below size at ~21:19 and nothing evicted fast enough (not code-read here, inferred from census).
- GROWER 2 (swap): swapfiles 30 -> 43 GiB (10 new 1 GiB files since 19:42; swapusage 40.0 -> 44.0 GiB at 22:04, 41.0 at 22:10, 40.0 at 22:13). Cause: `fseventsd` (root, pid 107, up 4d20h) holds 40 GiB, 34-37 GiB compressed (top -o cmprs); bun 23443 (cache server) 6-8 GiB compressed. Memory, not product code: fix needs root `sudo launchctl kickstart -k system/com.apple.fseventsd` by the human (I cannot; sudo needs password, and I never kill others' pids).
- Images (allocated, ls -s): semio .cache/b r 24.2 (was 18.9 at 16:00, +5.3), g 16.7, d 11.6, p 4.0, t 3.8, n 0.6, o 0.5; play clone r 123.5 (cap), p 3.8, t 2.4, d 2.2. Not the 64 GiB drop (images flat since 20:25 mtime of r).
- Not growers: old scratchpad 15.7 GiB total (spare-fuDDx3), spare-1dOdZf 4.2; ~/Library/Caches/semio, ~/.l (APFS clones, du never finished; H267: deleting frees 0 B).
- ~/.cache has ~89 old per-lane dirs from 10/17-10/18 (c4p*, c5*, c6*, r*, ...); their sizes: see cache-top below if recorded; not deleted (outside the dead-scratch rule).
## Relief done
`repo cache cas gc --unreferenced`: 5.15 GiB. No hand deletes. Coordinator's `repo remote-cache gc` is the real relief for the 507.
## Left / recommended
1. Human: restart fseventsd (sudo) to return ~30+ GiB of compressor/swap.
2. Root fix (not staged): the remote-cache cap must use a stable floor not host-free-following, or its eviction must run before the cap shrinks (server evicts pinned LRU when size > cap, per tick).
3. ~/.cache old lane dirs: owner decision, see below.

## 22:25 update (coordinator question: live store dir)
- The 507 "store holds 76.9 of 74.5 GiB cap" is the HOST CAS ~/.cache/semio/cas/v1 (cas/guard, cap from cas/partition), NOT the HTTP remote cache: `~/.cache/semio/cas/remote-cache` holds only `v1/main/nx` (1 entry, 96 B; `repo remote-cache gc --dry-run --directory /Users/ueli/.cache/semio/cas/remote-cache` plans 0 removals). So `repo remote-cache gc` is the wrong relief; the right one is `repo cache cas gc` (guard sweeps) and it only frees unreferenced objects.
- 22:11 the cache server restarted (pid 23443 -> 39668); its pin holder file `remote-cache-live-<pid>.json` in cas/v1/h is absent until its index is read (~15 min), so the 76 GiB is momentarily unpinned but is the server's working set: I did NOT collect it (would wipe the live cache and race the server re-pin). Free 74.1 GiB at 22:23, CAS 80 GiB.
- Default-dir fix for `remote-cache gc` (.🧬semio/🦑️repo/⚡️cache/remote-cache vs the ledger's remote cache home) NOT staged: the unit-cache fleet server's store is the CAS, not that directory; mapping them needs a design decision (which store `remote-cache gc` means) that I did not verify by running.

## Late numbers (m1, du apparent, 21:58-22:2x)
~/.l 403.8 GiB apparent (APFS clones, double counted, not real); ~/.sinc 291.9 (play clone, protected); /Users/Shared/semio-store 69.3 GiB (not yet attributed); ~/Library/Caches/semio 46.5; VM 40.0; ~/.cache/semio/cas 79.3.
