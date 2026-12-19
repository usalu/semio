# Coordinator disk growth on g1-server (2026-12-19, ~01:45 to 02:25 UTC)

## Result
Free space on `/System/Volumes/Data`: 70 GiB at 01:40Z, 72-78 GiB until 02:05Z, then 130.9 GiB at 02:06Z, 126.5 GiB at 02:25Z. The 55 GiB jump at 02:06Z is not mine: another actor removed `🗑️generated/play-native` (the mounted `cs.sparseimage`, 55 GiB allocated, content 50 GiB, mtime Dec 18 15:05, so it was not growing). The 110 GiB target is met, but the disk is still being consumed at about 12 GiB/h, so it will fall back under the 74.11 GiB reserve in roughly 4 h unless the drivers below are bounded.

## History (fleet-monitor.jsonl, g1-server `diskFreeBytes`)
Free fell steadily at 10-12 GiB/h in sawtooth steps: 142 GiB (12:00Z Dec 18), 105 (16:00), 80 (21:00), 100 after the 22:40Z cleanup, 75.7 (23:29Z), 87.7 (00:36Z, retirement), 70.3 (01:40Z). Each fall stops near the reserve (73-75 GiB) because the cache retires entries when within the margin of the reserve, then free climbs again and the cycle repeats. So the floor of the sawtooth is the reserve itself: whatever free room exists is consumed.

## Growth drivers (blocks allocated, sampled twice)
| Consumer | 02:08-02:18Z | 02:18-02:25Z | Rate |
|---|---|---|---|
| `~/.cache/semio/cas` (24.58 -> 25.83 -> 26.57 GB; `v1/o` objects 25 GiB, `v1/k` 20 GiB) | +1.2 GiB / 10 min | +0.7 GiB / 7 min | 6-7 GiB/h |
| `.cache/b/r/fixed.dmg` (unit store image, 32 GiB apparent, allocation 20.3 -> 21.3 -> 21.9 GiB) | +0.75 GiB / 20 min | +0.77 GiB / 7 min | 2-6 GiB/h |
| `~/.l/3f08/x/p-16c1dec9/fixed.dmg` (apparent 11.5 GiB, allocation 6.5 -> 7.8 GiB) | +1.3 GiB / 20 min | flat | bursty, bounded by apparent size |

Not growing: `/Users/Shared/semio-store` (blobs written in the last 60 min: 0.08 GiB, 180 min: 0.17 GiB; 115 GiB total but static), `.cache/f` (4.9 GiB), `.cache/b/d` (23 GiB, static directory partition), `/private/var/folders` (5.6 GiB), `.cache/scratch` (39 MB, 217 leftover dirs and 7 leaked mounted `fixed.dmg` scratch images of 32-64 MB each), `~/.cache/semio/native-fallback` (0.6 GiB), `~/Library/Caches/semio/*` (about 4.5 GiB, static), ticket `🗑️generated/*` (all under 16 MB except `play-native`). No APFS local snapshot beyond 1 listed entry; no deleted-but-open files over 100 MB (`lsof +L1`). Docker.raw and user data untouched.

## Root cause
The CAS census (`~/.cache/semio/cas/v1/census.json`) classes 17.8 of 20.9 GiB as `held`: the holders are unit caches, `native-fallback/u` 11.7 GiB (5515 entries), `.cache/b/r/m/u` 4.4 GiB (7177 entries), `p-16c1dec9/m/u` 1.7 GiB, plus a 2.8 GiB pin of the live remote cache. Held objects are only released by retirement under pressure. The cap in force is `store + free - reserve` (`casEffectiveCapBytesV1`, `🏗️build/🗄️cas/🌡️partition/🟦️.ts`), measured: cap 82.1 GB at free 136.7 GB, reserve 79.6 GB, used 25.1 GB. That formula allows the cache to grow until free equals the reserve exactly, leaving no room for the other consumers on the same volume (the sparse unit store images allocate blocks that are never returned, builds, tmp). Every such consumer therefore pushes free below the reserve, the cache answers `507`, and units compile locally. The cache is bounded, but its bound has zero margin.

## Reclaimed
Nothing by me: the ticket experiment dirs (handover, regress, local-unit, lock, lock2) total 45 MB, not worth a destructive command, and the 55 GiB image was already gone; the safety check refused my `rm -rf "$G/$d"` form and I did not work around it. No snapshot thinning needed. Scratch script `disk-growth-sample.sh` is left in the ticket folder.

## Recommended fix (not applied)
1. In `casEffectiveCapBytesV1` subtract a declared growth margin from `hard` (schema value in the cas sizing policy, 25 GiB on the 926 GiB host as the earlier note in `cache-stall-offload.md` advised), then regenerate the json vectors (`🧪️tests/🟦️.ts` line 710) and the sqlite oracle for them. Not applied: it changes every expected vector of the shared test and promotion currently fails for another reason, so I judged it better not to leave a half-edited vector set in the shared tree.
2. Bound the sparse unit-store images: reclaim freed blocks of `fixed.dmg` (`hdiutil compact` is not available for fixed images; recreate or use ASIF) or count their allocated growth in the partition budget.
3. Retire `.cache/scratch` leaked images (7 mounted `fixed.dmg` of dead pids).
