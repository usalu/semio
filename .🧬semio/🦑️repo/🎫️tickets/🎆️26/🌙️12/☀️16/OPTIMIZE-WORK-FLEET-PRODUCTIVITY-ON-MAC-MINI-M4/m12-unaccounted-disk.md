# g1-m12: the unaccounted ~105 GB of the disk census

## Evidence
- `fleet mesh call g1-m12 status` (census block): used 229.8 GB (`volumeBytes - freeBytes` of statfs), accounted 117.6 GB, `complete:false`, 2 of 125 folders pending (`home:Documents` 55.4 GB / 827 754 files and `library:Library/Caches` 14.2 GB / 454 303 files), census started 1797657291340 (>5 h), `updatedMs` moves forward on every collect only.
- `collect.jsonl` of g1-m12: the census grew 72.1 -> 103.9 -> 109.5 GiB over three collect calls. It is therefore not stuck, it is starved: it is walked only inside `collect` with `budgetMilliseconds` 10 s (4 s grace), the walk of a pending folder gets about 5 s of it, and the two pending folders are the two largest trees of the machine.
- g1-server (same layout, this machine) shows what the rest is: `diskutil apfs list` of the 994.7 GB container: Macintosh HD (sealed system volume) 13.8 GB, Preboot 9.8 GB, Recovery 1.5 GB, VM 3.2 GB, Data 868.3 GB. These 28 GB are in the `used` figure of statfs (it is the whole APFS container) but in no folder of the census, never reclaimable. `diskutil info -plist /System/Volumes/Data` gives `APFSContainerSize`, `APFSContainerFree`, `CapacityInUse`, so the split is one cheap read-only call.
- Disk images are plain sparse files (`fixed.dmg`, apparent 17 GB, allocated 0.04-33 GB) that only grow: on g1-server `.cache/b/r/fixed.dmg` 33 GB, `.l/3f08/x/p-16c1dec9/fixed.dmg` 4 GB, `.cache/b/g` 1.2 GB. They are counted by allocated blocks once the walk reaches them, but they sit inside the two pending trees, and three placements were in no collect category: `~/.sr/<hash>/fixed.dmg` (m12: 2 files, 13.3 GB, mounted at `.sr/5b3a../m`), `~/.l/<hash>/x/<name>/fixed.dmg` and `<launcher cache>/state/<hash>/rust-substrate/compiler-volume/<name>/fixed.dmg` (m12 mounts one at `.../3f08bbea/rust-substrate/compiler-volume`). Collect only knew `<worktree>/.cache/b/*/fixed.dmg` (build-images, 2.7 GB, held by 2 processes).
- g1-m12 `partitions.json`-style report (`.cache/f` store record): the worktree alone is `.git` 20.9 GB (packs 17.9 GB + `cursor/crepe` 2.8 GB), `.🧬semio` 12.6 GB, `.cache/b/t` 12 GB, `d` 2.8 GB, `.cache/f` 3.5 GB: Documents is about 55-60 GB and nearly measured.

## Budget of the 105 GB (m12, 213.7-216 GiB used)
| part | size | where | reclaimable |
|---|---|---|---|
| sibling volumes (system, preboot, recovery, VM) | about 28 GB (g1-server 28.3 GB) | APFS container, no folder | no |
| Data volume bytes outside every walked folder or in the pending trees (Library/Caches, rest of Documents, images placed outside `.cache/b`, `/System/Library/AssetsV2`, `/private/var/tmp`, ...) | about 77 GB | see census `volume.unwalkedBytes` after the fix | partly (placed images, stale runtimes) |
| purgeable space / local snapshots | none: `local-snapshots: / has no local snapshots to thin` | | n/a |

## Root causes
1. `used` includes the sibling volumes of the container, the census never said so, so 28 GB looked like a leak.
2. The census ran only in `collect`, before the reclaim steps, with a fixed 10 s; one unfinished tree can never finish while it keeps growing, and there was no upper bound (`partial` for ever).
3. A directory that found the 4000 entry stack full was dropped (`dropped++`) and never counted: wide trees (Zotero on g1-server: 174 dropped) were silently under-counted and still reported `done`.
4. Disk images were not classified and three placements were in no collect category.

## Fix (files)
- `🕸️mesh/🔭️census/🟨️.mjs`, `🟨️.d.mts`: overflow instead of drop, `images` (largest image files by allocated bytes), `censusBoundV1` (a folder that walked `unitMilliseconds` closes as `bounded` with its open directories named, so the census always ends), `cancelled` (stops on `collect.cancel`), `continuedBudgetMilliseconds` for an unfinished census, `censusVolumeV1` (container split) and the report fields `volume`, `progress`, `images`, `imageBytes`.
- `🕸️mesh/🟨️.mjs`: the census runs after the reclaim steps (a long census never delays freeing), new category `placed-images` (tier 5) with `meshPlacedImagesV1`, `mountsOf` port (retire releases every mount the image has, never forced, never a holder, never a repository owned name such as `p-<hash>`, never a young image), the whole partition folder of an idle placed image is removed.
- `🕸️mesh/🧬️schema/🔣️.json`: policy `continuedBudgetMilliseconds` 60 s, `unitMilliseconds` 10 min, `imageNames`, `maximumImages`, `volume`; extra census roots (`/private/var/tmp`, `/private/tmp`, `/private/var/root`, `/System/Library/AssetsV2`); `Census` result fields; EN/DE notices name sibling, unwalked and image bytes.
- Tests: `🔭️census/🧪️tests/🟦️.ts` (+fixture vectors and Python oracle), `🧪️tests/🖼️placed-images.test.ts` (`find` as oracle).

## Tests
- census `🧪️tests/🟦️.ts`: 13 pass (6 new: overflow without drop vs `du`, images vs Python oracle, container split vs `diskutil apfs list` of this machine, bounded closing, cancel, continued budget); Python oracle extended (images, volume vectors).
- `🧪️tests/🖼️placed-images.test.ts`: 2 pass (`find` oracle; removal, repository owned, quiet and held rules).
- whole mesh directory: 200 tests, 192 pass; the 8 failures are in `🛰️ensure` (fixture has `retryProbe`, `enrolmentFlight`, `snapshotWindow`, `fileBudget` that the schema lacks: another agent's change) and `🚨️emergency` (retained-mounted cases), none touch the census or images.

## Run on g1-m12 (old code, the fleet has not adopted the fix)
- `collect` freed 0.9 MB (run logs); floor not reached (free 13.0 of 24.0 GiB). Blocked: worktree-source 25.1 GiB census-only, build-images 2.6 GiB held (8 processes), replica-state 2.0 GiB, worktree-cache 0.8 GiB not-aged.
- The census advanced again: accounted 123.7 GiB of 215.2 GiB used, pending 1 (Documents 58.7 GB, 968 341 files); `Library/Caches` finished at 26.2 GB (it was 14.2 GB while partial), so about 12 GB of the earlier gap sat in an unfinished Library/Caches (`semio/state`, runtimes, compiler volume). Remaining unaccounted 91.6 GiB = about 28 GB sibling volumes + about 63 GB not yet walked (rest of Documents) or outside the old roots.
- With the adopted fix: `placed-images` will retire idle `~/.sr/*` (13.3 GB), compiler-volume and `.l/*/x/*` images (never `p-*`, never held, never younger than 15 min). The `.sr/5b3a...` volume is mounted: it frees only when no process holds it.
