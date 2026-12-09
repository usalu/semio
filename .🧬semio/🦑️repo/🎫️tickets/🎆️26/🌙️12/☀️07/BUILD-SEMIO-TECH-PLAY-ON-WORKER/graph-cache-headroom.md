# Graph cache headroom failure of `repo run workspace:deps-wasm`

## Which partition
- Partition `graph`, image `.cache/b/g/fixed.dmg`, mounted at `.cache/b/g/m` (APFS, `/dev/disk23s1`).
- Declared capacity: `partitions.graph.capacityBytes` = 6 GiB and `elastic.graph.minimumBytes` = 6 GiB (`budget/🔣️policy.json`). The born image is 4 GiB (born 30 Nov, `image.json` pins 4294967296); `repo cache status` says "image is 4.00 GiB but 6.00 GiB are declared: recreate pending".
- The Nx graph store (`.cache/b/n/m`, 1.5 GiB image, 35% used, 1.0 GiB free, 6 namespaces of 63-81 MiB each plus 235 MiB `nx/graphs`) is a different image and is not the one that failed. The failing check is `recoverBuildGraphImageHeadroomHeldV1` on the graph image: 1 GiB physical floor (`OptionalQuota.Headroom.minimumAvailableBytes`), 0.98 GiB free before, 1.058 GiB after retirement was short by 16 MiB.

## What fills the 4 GiB graph image (3.3 GiB used at failure)
| Subtree | Size | Governed by |
|---|---|---|
| `inference/selections/*` (41 selections) | 2.5 GiB | partly |
| - `inference/emoji-project-json.publication.json` (37 files) | 692 MiB | nothing |
| - `inference/emoji-project-json.receipt.json` | 102 MiB | nothing |
| - `inference/ob`, `inference/*.records` | about 85 MiB | optional quota |
| - `sa/` | 285 MiB | nothing |
| - `np`, `rr`, `mr` | 255 MiB | optional quota (1 GiB cap, low water 512 MiB, holds 268 MiB) |
| `inference/progress` (11 scopes) | 1.1 GiB | owner-checkpoint sweep (10% of capacity, 7 d, only at next open) |
| `selected/` | 342 MiB | headroom retirement (selected pairs) |
| `build-input-closures` + `build-lock-closures` | 83 MiB | closure retirement (5813 unreferenced, 64 MB) |
| `snapshots`, `admission`, `retired` | 60 + 58 + 11 MiB | snapshot retention |

## Root cause
1. The retirement ladder (`closures` -> optional groups -> orphan admissions -> snapshots -> selected pairs) can only free what the optional quota (268 MiB, below its low water mark) and the 64 MB of unreferenced closures hold. About 2.5 GiB of publication, receipt, `sa` and progress data are outside every retirement class, so retirement freed 74 MB (75 files: selected pairs and closures) and could not reach 1 GiB.
2. The escape hatch, elastic growth of the image, was impossible on this host. `growHostFreeFloorBytes` of the graph rule was 24 GiB (25769803776). The growth ceiling is `hostFree + imageAllocation - max(floor, 5%)` = 23.4 + 3.3 - 24 = about 2.7 GiB, below the 4 GiB image, so `elasticHeadroomPlanV1` answers `refuse: host-free` for every request. Any worker with 24 GiB or less free on its volume can never grow its graph image, and it also never reaches the declared 6 GiB (recreate pending).
3. Hypotheses checked: not orphan namespaces (the 6 Nx namespaces are 63-81 MiB each and belong to the 6 implementation ids; they sit in the 1.5 GiB nx image, not in graph). Capacity 4 GiB is small for 41 selections but the declared capacity is already 6 GiB; only growth is blocked. The host check does not measure host free against a reservation inside the retirement; it enters through the growth floor above.

## Fix
- `budget/🔣️policy.json`: `elastic.graph.growHostFreeFloorBytes` 24 GiB -> 8 GiB (the percent floor stays 5% of host free + allocation). The graph image is small and grows in 50% steps, so it may keep a smaller host reserve than the Rust and products images (they keep 24 GiB). On this host the ceiling is now about 18 GiB, the next pressure grows the image 4 -> 6 GiB and the `recreate` toward the declared size can proceed.
- `budget/🧪️tests/🟦️.ts`: the growth expectation `elasticGrowthV1(graph,6 GiB,20 GiB)` now reads the new floor (host free 8 GiB -> no growth).
- New test `budget/🧪️tests/🌱️graph-growth/🟦️.ts`: the failing facts of this host (859 MiB free, 4 GiB image, 24.3 GiB host free, 3.2 GiB allocated) must produce a `grow` plan that keeps the host floor; the ceiling matches an independent `python3 -I` computation.
- Not done (residual): per-selection publication/receipt/`sa` retirement needs new member roles in the closure retirement plan (schema, scan, names, tests); it is a larger change and was not attempted. With growth working the image is bounded only by `elastic.graph.maximumBytes` (32 GiB).

## Reclaim
`repo cache gc --area=graph-closures,graph-inference,graph-generations`: reclaimed 65.16 MiB of optional graph caches, graph free 859 MiB -> 1.01 GiB (just above the 1 GiB floor; target 2 GiB). The closure inventories (64 MB) were busy on this run (one writer), the scoped optional recovery was not run by the collector (needs the image exclusively). Nothing was deleted by hand.

## Biggest `.cache` subtrees (134 GiB logical, host free 24 GiB of 228 GiB)
`b/r` (rust) 32 GiB of a 96 GiB image; `b/d` (dependencies) 58 GiB logical on a 36 GiB image declared (33 GiB host, 9.8 GiB reclaimable by `repo cache gc --idle`); `b/p` (products) 28 GiB (14.1 GiB host, 315 MiB reclaimable); `b/g` 7.0 GiB; `b/t` 6.2 GiB; `f` 1.7 GiB; `b/n` 1.2 GiB; `b/o` 279 MiB; `test-sandbox` 73 MiB. `~/Library/Caches/semio` 1 GiB. The 9.8 GiB reclaimable in dependencies is the largest safe space available (`repo cache gc --idle`, not run here: it needs the idle images and other workers are active).

## Tests
- `repo test-file .../budget/🧪️tests/🌱️graph-growth/🟦️.ts`: 2 pass, 0 fail.
- `repo test-file .../budget/🧪️tests/🟦️.ts`: 26 pass, 0 fail.
