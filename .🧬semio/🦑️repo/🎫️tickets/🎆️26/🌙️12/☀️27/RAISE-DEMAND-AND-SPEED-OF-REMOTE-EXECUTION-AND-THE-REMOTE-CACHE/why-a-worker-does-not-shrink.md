# Why the store on g1-m20 "does not shrink" (27 December, about 22:25)

Sources: `m20-cleanup-failure-lines.txt` (run of 22:00), `partitions.json` of each machine, the code. Read only; not reproduced by a test yet.

## 1. The store is not large. The line adds the images to it.
The line says "53.71 GiB kept, 2916.2 MiB protected". In `cas/collector/plan.ts` kept = protected + candidates + `externalBytes`; `externalBytes` is `cacheSizeChargeV1`: the recorded sizes of the images and other caches (`cache-gc/command`, `collectHostStoreV1`). Nothing was evictable, so the store has about 2.9 GiB and about 51 GiB are other areas (recorded sizes, not broken down in the output).
"The store holds only 53.71 GiB of it (23.5%)" is therefore wrong.

## 2. The same sum drives the eviction (by reading)
The cap is worked out for the store alone (here the minimum, 1 GiB; target 768 MiB; 53.71 GiB - 54227.4 MiB = 0.75 GiB fits). It is compared with store + images. A full `cache gc` on any machine whose images exceed the cap thus removes every free object and the local unit cache entries down to the protected floor (0.13 GiB per holder on m20), every 20 minutes. This gives little space and costs local hits. How many hits: not measured.

## 3. Where the space is: NOT KNOWN YET (corrected about 22:40)
An earlier version of this file said the space is in fully allocated, nearly empty image files. **That was wrong.** `partitions.json` reports every `fixed.dmg` with its maximum size: `partition-census/🟦️.ts` (`const rounded=allocated(size,cluster)`) works from the file LENGTH, not from its blocks. All rows are exactly equal to `capacityBytes`. Found by worker-readiness and lean-builds.
- m18, measured elsewhere: `p/fixed.dmg` 0.04 to 3.4 GB; `d/fixed.dmg` about 23 to 25 GB, really large.
- For all other machines the real use is not known.
- m20 has no image file for `d`, so its space is elsewhere. Its counted areas come to at most 69 GiB, of about 218 GiB in use, and that sum contains the wrong 24 GiB for `p`.

## 4. Real blocks (worker-readiness, census of 21:29 to 21:56, GB)
Source: `disks-m20-m18-m12-m01-2026-12-27.md` in EVERY-WORKER-READY-AND-SELF-HEALING.
- **m20** (free 10.8): checkout 29.6+, `~/.cache` 28.6+, other volumes 27.6, `/private/tmp` 16.1 (of it `wfc-build-cs` 14.3 in two images), `~/.l` 13.0+ (of it the lane image `p-16c1dec9` 8.7); not walked 73.6.
- **m18** (free 8.8): checkout 58.1+ (of it `.cache/b/d/fixed.dmg` 25.3), other volumes 45.1, `~/.l` 9.4+ (lane image 4.4); not walked 59.5.
- **m12** (free 5.4) and **m01** (free 7.7): mostly not walked (163.5 and 140.3).
- The store lies in `~/.cache/semio/cas`; there is no separate figure for it on these machines.

## 5. Image files can give space back while in use; nobody calls it (by reading)
- A `fixed.dmg` is sparse: blocks grow with writing. An "online kick" exists (`🍎️image/👟️kick`): a small `semio-trim` volume in the same container is made and removed, the freed blocks go back to the disk, the image stays mounted and in use, shared lease only. Declared conditions: slack at least 1 GiB and file at least twice the contents; 128 MiB below 48 GiB free on the host.
- Its only entrance for a partition, `reclaimImageIfQuiescentV1` (`📥️opening/♻️reset/🧰️maintenance/🟦️.ts:118`), is referenced by tests only.
- `d` in real blocks: m18 25.3 GB, m08 24.2, m17 23.4, m22 22.7 (maximum 29.18). Used inside: NOT known anywhere (file counts stop after 35 to 45 s). On m18 the file went from 24.36 to 22.93 GiB within an hour by itself. The stage will measure and print it.
- `p-16c1dec9` is the Rust compiler store for macOS builds: needed, no left-over.
- No owned way from image to directory was found.

## 6. The failure at the end of the clean-up (reproduced, image doubled)
Both callers of the non-waiting maintenance (source cuts on `products`, Nx toolkits on `tools`) fail the run, each alone. After a failure on `tools` the source-cut step says "busy" although its image is free: its text search matches "admission closed".

## Next
1. m18: can the dependencies image (25.3 GB) give space back? Lane image `p-16c1dec9` on m20, m18, m12: who holds it? `wfc-build-cs` and `semio-wfc` on m20: the person decides.
2. The sum in 1 and 2 as a stage: images do not count against the store's own cap; the line names both separately.
3. The census takes blocks instead of length (file under `🛰️sidecar/🚦️ready`: ask who owns it).
