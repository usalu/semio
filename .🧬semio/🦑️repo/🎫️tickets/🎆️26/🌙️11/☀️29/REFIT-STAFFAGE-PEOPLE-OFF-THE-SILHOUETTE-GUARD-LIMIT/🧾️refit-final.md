# 🧾️ Refit Final: 34 People Off the Silhouette-Guard Limit (2026-12-12, lane `fable-refit`)

Takeover of the interrupted finishing lane REFIT-D after the reboot. Every statement below was measured today on the catalog file of the moment (digest in the table); nothing is taken from an earlier report.

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `C` = `S/🗂️catalog`, `K` = this ticket folder, `D` = `K/🧰️refit-D` (tools, kept), `GEN` = `K/🗑️generated/D` (logs, to delete at the close). Every run went through `D/q.sh`, which is `repo capacity run --memory=<MB>`, one at a time (500 to 1100 MB reserved; largest process 813 MB, except one profiler run, section 4).

## 1. Result

**34 of 34 people are proven on the catalog file of this moment**: every distance check of the silhouette guard uses at most 75 % of its limit, the check CLI says ✓ and the full proof chain is clean on the same digest. Needs refit: none. Needs proof only: none.

- The limit: the silhouette guard allows a boundary distance of twice the smallest feature of the scale (15, 30, 60, 150 mm at 1:50, 1:100, 1:200, 1:500). The ticket asks for at most 75 % of it. `D/exact.ts` prints the unrounded share. The guard counts the distance in cells (1.875 mm at 1:50), so 11.25 mm is exactly 75.00 %: a person at 75.00 % is on the target, one cell (12.5 points) under the next value the guard can report. No rule, tolerance or assertion was changed.
- The table of the takeover (`D/table.sh`, section 2) ran for all 34 on today's code: unrounded shares, guard, `validateAsset`, three-views sweep and the check CLI. 33 were clean, `cyclist` failed the check CLI.
- The proof chain (`D/prove.sh`: gate over every subject, official scan, guard with `validateAsset` and sweep, largest share, check CLI, the matrix of the asset over its 252 cells, file unchanged at the end) is complete on the digest of the moment for all 34. 33 proofs are those the previous session of this lane wrote between 11:00 and 14:02 (the files have not changed since: same digest); the one of `cyclist` is new (20:05, after its second edit).
- No IoU of any view at any scale is lower than before the ticket (`D/report.py` against the pre-ticket measure in `GEN/was`), including `person-with-guide-dog` and `person-with-white-cane`.

## 2. The 34 people on the catalog files of this moment

| Person | File (sha-256) | Largest share of the distance limit in %, 1:50 / 1:100 / 1:200 / 1:500 | Largest | Guard, `validateAsset`, sweep | Check CLI | Proof chain | Matrix cells of 252 | Matrix cells that are not `ok` | Proven |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `barista` | `8d7dc7ed0524ddbd` | 75.0 / 57.5 / 67.5 / 36.5 | 75.00 | OK | ✓ | 9/9 | 140 ok, 0 fail | 91 group-drift, 21 range-end | yes |
| `basketball-player` | `5b09ebe6e027e8a4` | 75.0 / 67.3 / 60.4 / 24.1 | 75.00 | OK | ✓ | 9/9 | 28 ok, 0 fail | 224 group-drift | yes |
| `construction-worker-with-shovel` | `0592c1de83074853` | 75.0 / 75.0 / 40.9 / 22.8 | 75.00 | OK | ✓ | 9/9 | 168 ok, 0 fail | 84 range-end | yes |
| `courier-with-hand-truck` | `7b19fb23f147cd6b` | 72.9 / 75.0 / 55.3 / 23.9 | 75.00 | OK | ✓ | 9/9 | 63 ok, 0 fail | 189 group-drift | yes |
| `cyclist` | `bff4b123d36645f2` | 75.0 / 75.0 / 71.2 / 67.0 | 75.00 | OK | ✓ | 9/9 | 112 ok, 0 fail | 140 group-drift | yes |
| `jogger` | `609751d0e69ed08b` | 75.0 / 55.9 / 57.5 / 37.1 | 75.00 | OK | ✓ | 9/9 | 252 ok, 0 fail | none | yes |
| `leaning-person` | `629c0ea13988efe8` | 62.5 / 72.9 / 48.1 / 20.6 | 72.89 | OK | ✓ | 9/9 | 231 ok, 0 fail | 21 range-end | yes |
| `parent-with-stroller` | `a8d288b41caf8e71` | 75.0 / 70.7 / 61.0 / 41.9 | 75.00 | OK | ✓ | 9/9 | 0 ok, 0 fail | 210 group-drift, 42 range-end | yes |
| `person-carrying-ladder` | `37b1ced8ed4d6f70` | 75.0 / 75.0 / 75.0 / 72.8 | 75.00 | OK | ✓ | 9/9 | 21 ok, 0 fail | 126 group-drift, 105 range-end | yes |
| `person-checking-watch` | `aa335e479a59ac52` | 75.0 / 69.5 / 57.1 / 13.7 | 75.00 | OK | ✓ | 9/9 | 133 ok, 0 fail | 119 group-drift | yes |
| `person-hanging-laundry` | `198b9757dd7f4e6a` | 70.7 / 75.0 / 72.5 / 36.0 | 75.00 | OK | ✓ | 9/9 | 0 ok, 0 fail | 189 group-drift, 63 range-end | yes |
| `person-stretching` | `31dfbbd91ad2867a` | 75.0 / 39.5 / 31.8 / 17.9 | 75.00 | OK | ✓ | 9/9 | 252 ok, 0 fail | none | yes |
| `person-sweeping` | `e2e731c18cfbb740` | 75.0 / 75.0 / 53.5 / 51.5 | 75.00 | OK | ✓ | 9/9 | 63 ok, 0 fail | 126 group-drift, 63 range-end | yes |
| `person-with-guide-dog` | `1a40e2dd2a1bf104` | 75.0 / 75.0 / 55.6 / 33.5 | 75.00 | OK | ✓ | 9/9 | 0 ok, 0 fail | 252 group-drift | yes |
| `person-with-white-cane` | `569e5f7bfeed2797` | 70.7 / 55.9 / 47.9 / 31.8 | 70.71 | OK | ✓ | 9/9 | 175 ok, 0 fail | 77 group-drift | yes |
| `photographer-with-camera` | `227fc8af1dc4241c` | 62.5 / 70.9 / 62.4 / 39.2 | 70.90 | OK | ✓ | 9/9 | 147 ok, 0 fail | 84 group-drift, 21 range-end | yes |
| `picnicker-sitting-on-ground` | `13e1f7c3eb0e7311` | 63.7 / 72.9 / 69.9 / 25.2 | 72.89 | OK | ✓ | 9/9 | 42 ok, 0 fail | 189 group-drift, 21 range-end | yes |
| `pregnant-person` | `9f23d1a7b077d073` | 39.5 / 62.5 / 39.9 / 17.7 | 62.50 | OK | ✓ | 9/9 | 238 ok, 0 fail | 14 group-drift | yes |
| `presenter-at-flipchart` | `d81cc2fb743c957e` | 62.5 / 75.0 / 62.5 / 21.2 | 75.00 | OK | ✓ | 9/9 | 84 ok, 0 fail | 168 group-drift | yes |
| `schoolchild-with-backpack` | `6b91f92c2b88897d` | 62.5 / 62.7 / 67.4 / 27.0 | 67.41 | OK | ✓ | 9/9 | 84 ok, 0 fail | 168 group-drift | yes |
| `seated-office-worker` | `22d3a7c7b9ea413e` | 67.3 / 50.0 / 52.3 / 18.4 | 67.31 | OK | ✓ | 9/9 | 28 ok, 0 fail | 224 group-drift | yes |
| `sleeping-person` | `868ecb96a85281ca` | 67.3 / 75.0 / 50.0 / 20.0 | 75.00 | OK | ✓ | 9/9 | 252 ok, 0 fail | none | yes |
| `standing-phone-user` | `182f87ea9742ae47` | 72.9 / 47.0 / 54.9 / 22.4 | 72.89 | OK | ✓ | 9/9 | 140 ok, 0 fail | 112 group-drift | yes |
| `sunbather-on-towel` | `ea399647fc4a671e` | 75.0 / 46.9 / 23.4 / 6.8 | 75.00 | OK | ✓ | 9/9 | 98 ok, 0 fail | 91 group-drift, 63 range-end | yes |
| `surveyor-with-total-station` | `36049fe0db5a86b5` | 53.0 / 51.5 / 71.1 / 27.2 | 71.14 | OK | ✓ | 9/9 | 0 ok, 0 fail | 189 group-drift, 63 range-end | yes |
| `teenager-with-headphones` | `bff75c811cc1ca09` | 75.0 / 66.9 / 54.6 / 15.5 | 75.00 | OK | ✓ | 9/9 | 196 ok, 0 fail | 56 group-drift | yes |
| `tennis-player` | `bdbc483b0ae37073` | 63.7 / 62.5 / 46.8 / 25.4 | 63.74 | OK | ✓ | 9/9 | 0 ok, 0 fail | 231 group-drift, 21 range-end | yes |
| `tour-guide` | `764795e0fe0a4ede` | 72.9 / 72.9 / 58.8 / 21.1 | 72.89 | OK | ✓ | 9/9 | 56 ok, 0 fail | 154 group-drift, 42 range-end | yes |
| `traveller-with-rolling-suitcase` | `0e30813c6e1d6d35` | 75.0 / 75.0 / 59.9 / 23.9 | 75.00 | OK | ✓ | 9/9 | 105 ok, 0 fail | 105 group-drift, 42 range-end | yes |
| `waiter-with-tray` | `2f4cd97ce79fc0bc` | 75.0 / 50.0 / 46.9 / 32.9 | 75.00 | OK | ✓ | 9/9 | 112 ok, 0 fail | 98 group-drift, 42 range-end | yes |
| `walking-commuter` | `962324145e66ae8e` | 63.7 / 62.5 / 70.4 / 23.5 | 70.41 | OK | ✓ | 9/9 | 224 ok, 0 fail | 28 group-drift | yes |
| `waving-person` | `0da3594213368459` | 67.3 / 63.7 / 58.3 / 27.5 | 67.31 | OK | ✓ | 9/9 | 70 ok, 0 fail | 182 group-drift | yes |
| `worker-with-jackhammer` | `c3f521ce39076ab9` | 72.9 / 74.0 / 38.3 / 29.1 | 74.05 | OK | ✓ | 9/9 | 63 ok, 0 fail | 126 group-drift, 63 range-end | yes |
| `worker-with-pallet-jack` | `95a75297369c26e3` | 75.0 / 63.7 / 37.5 / 16.3 | 75.00 | OK | ✓ | 9/9 | 168 ok, 0 fail | 84 group-drift | yes |

Columns: the shares are the largest of the three views per scale, unrounded (`exact.ts`). `Proof chain` counts the nine clean checks of `prove.sh` on the digest shown. Matrix cells that are not `ok` are the two reported tiers of the suite (`group-drift`: a bone drawn in several shapes whose extent differs between two views in some pose; `range-end`: a pose at the end of a joint range); neither is a failure of the matrix and no cell fails. They are listed because they are not `ok`; this lane did not work on them.

### Before the ticket and now

Boundary distance in mm as the guard prints it (side / front / plan per scale), the largest share of a limit, and the lowest IoU; the last column names every view whose IoU fell (none).

| Person | Before: mm side/front/plan per scale | Largest share before | Now | Largest share now | Lowest IoU before → now | Views with lower IoU |
| --- | --- | --- | --- | --- | --- | --- |
| `barista` | 1:50 13.7/11.3/15.0; 1:100 15.0/30.0/17.2; 1:200 40.5/39.4/19.3; 1:500 54.7/40.5/17.5 | 100% | 1:50 11.3/11.3/11.3; 1:100 15.0/16.8/17.2; 1:200 40.5/39.4/19.3; 1:500 54.7/40.5/17.5 | 75% | 0.9270 → 0.9270 | none |
| `basketball-player` | 1:50 13.3/15.0/13.1; 1:100 26.3/28.6/24.0; 1:200 30.7/36.2/33.9; 1:500 29.8/36.2/20.2 | 100% | 1:50 9.4/11.3/7.7; 1:100 20.2/15.0/7.6; 1:200 30.7/36.2/33.9; 1:500 29.8/36.2/20.2 | 75% | 0.9322 → 0.9322 | none |
| `construction-worker-with-shovel` | 1:50 14.3/11.3/15.0; 1:100 21.9/24.0/27.2; 1:200 20.4/27.2/20.3; 1:500 15.3/129.8/27.8 | 100% | 1:50 10.1/11.3/11.3; 1:100 21.9/22.5/20.4; 1:200 20.4/24.5/17.7; 1:500 15.3/34.2/24.4 | 75% | 0.9340 → 0.9556 | none |
| `courier-with-hand-truck` | 1:50 15.0/14.3/13.3; 1:100 22.5/18.8/28.6; 1:200 25.5/21.2/33.2; 1:500 30.0/28.3/35.9 | 100% | 1:50 8.4/5.3/10.9; 1:100 22.5/18.8/15.5; 1:200 25.5/21.2/33.2; 1:500 30.0/28.3/35.9 | 75% | 0.9220 → 0.9220 | none |
| `cyclist` | 1:50 13.7/15.0/6.8; 1:100 30.0/22.5/22.5; 1:200 28.9/21.0/42.7; 1:500 81.7/100.6/51.4 | 100% | 1:50 11.3/11.3/6.8; 1:100 16.8/22.5/22.5; 1:200 28.9/21.0/42.7; 1:500 81.7/100.6/51.4 | 75% | 0.9251 → 0.9251 | none |
| `jogger` | 1:50 14.3/15.0/14.6; 1:100 22.8/16.8/27.3; 1:200 6.9/34.5/19.0; 1:500 20.7/55.6/26.9 | 100% | 1:50 10.1/11.3/9.4; 1:100 11.3/16.8/16.8; 1:200 6.9/34.5/19.0; 1:500 20.7/55.6/26.9 | 75% | 0.9263 → 0.9389 | none |
| `leaning-person` | 1:50 11.9/8.0/15.0; 1:100 23.7/23.7/15.4; 1:200 40.8/48.1/28.2; 1:500 24.5/40.8/30.5 | 100% | 1:50 7.5/8.0/9.4; 1:100 13.5/21.9/15.4; 1:200 19.2/28.9/27.5; 1:500 24.5/28.1/30.9 | 73% | 0.9393 → 0.9531 | none |
| `parent-with-stroller` | 1:50 6.8/11.3/15.0; 1:100 28.6/29.3/23.7; 1:200 31.6/36.6/28.3; 1:500 40.1/62.8/35.4 | 100% | 1:50 6.8/11.3/11.3; 1:100 13.5/21.2/15.0; 1:200 31.6/36.6/28.3; 1:500 40.1/62.8/35.4 | 75% | 0.9221 → 0.9237 | none |
| `person-carrying-ladder` | 1:50 13.1/14.6/15.0; 1:100 18.8/26.3/22.5; 1:200 22.5/22.5/45.0; 1:500 23.2/109.2/60.1 | 100% | 1:50 11.3/9.4/11.3; 1:100 18.8/15.9/22.5; 1:200 22.5/22.5/45.0; 1:500 23.2/109.2/60.1 | 75% | 0.9386 → 0.9386 | none |
| `person-checking-watch` | 1:50 12.0/12.0/15.0; 1:100 18.8/18.8/20.9; 1:200 34.3/28.4/16.6; 1:500 6.9/20.6/15.3 | 100% | 1:50 11.3/10.6/7.5; 1:100 18.8/18.8/20.9; 1:200 34.3/28.4/16.6; 1:500 6.9/20.6/15.3 | 75% | 0.9483 → 0.9483 | none |
| `person-hanging-laundry` | 1:50 13.3/11.4/12.0; 1:100 30.0/22.8/26.3; 1:200 36.9/14.8/52.1; 1:500 29.5/16.5/54.0 | 100% | 1:50 10.6/10.6/9.4; 1:100 22.5/10.6/11.3; 1:200 29.5/14.8/43.5; 1:500 29.5/16.5/54.0 | 75% | 0.9541 → 0.9541 | none |
| `person-stretching` | 1:50 12.6/12.0/13.3; 1:100 30.0/11.9/11.3; 1:200 20.1/33.6/17.0; 1:500 26.7/33.5/13.7 | 100% | 1:50 10.9/11.3/7.5; 1:100 10.6/11.9/11.3; 1:200 15.0/19.1/17.0; 1:500 26.8/13.4/13.7 | 75% | 0.9411 → 0.9488 | none |
| `person-sweeping` | 1:50 13.7/12.6/13.1; 1:100 30.0/30.0/20.2; 1:200 26.2/32.7/21.0; 1:500 78.4/39.2/31.7 | 100% | 1:50 11.3/11.3/9.6; 1:100 11.9/22.5/20.2; 1:200 20.4/32.1/11.6; 1:500 77.3/34.6/70.0 | 75% | 0.9273 → 0.9296 | none |
| `person-with-guide-dog` | 1:50 12.0/15.0/13.5; 1:100 25.2/22.5/13.5; 1:200 33.4/33.4/45.4; 1:500 47.2/47.2/50.2 | 100% | 1:50 11.3/10.9/10.1; 1:100 16.8/22.5/13.5; 1:200 33.4/33.4/25.2; 1:500 47.2/47.2/50.2 | 75% | 0.9228 → 0.9228 | none |
| `person-with-white-cane` | 1:50 9.4/15.0/14.6; 1:100 8.4/15.0/28.6; 1:200 20.0/28.3/28.7; 1:500 33.8/47.7/20.7 | 100% | 1:50 9.4/8.0/10.6; 1:100 8.4/15.0/16.8; 1:200 20.0/28.3/28.7; 1:500 33.8/47.7/20.7 | 70% | 0.9546 → 0.9546 | none |
| `photographer-with-camera` | 1:50 15.0/15.0/12.0; 1:100 30.0/29.3/29.2; 1:200 28.7/37.4/32.4; 1:500 20.9/20.9/58.9 | 100% | 1:50 9.4/9.4/7.5; 1:100 18.8/16.8/21.3; 1:200 28.7/37.4/32.4; 1:500 20.9/20.9/58.9 | 71% | 0.9329 → 0.9329 | none |
| `picnicker-sitting-on-ground` | 1:50 15.0/13.3/0.0; 1:100 16.8/21.9/0.0; 1:200 34.6/41.9/0.0; 1:500 16.4/37.8/0.0 | 100% | 1:50 9.6/9.4/0.0; 1:100 16.8/21.9/0.0; 1:200 34.6/41.9/0.0; 1:500 16.4/37.8/0.0 | 73% | 0.9244 → 0.9244 | none |
| `pregnant-person` | 1:50 6.8/13.3/13.7; 1:100 22.8/30.0/14.5; 1:200 23.9/19.9/12.3; 1:500 26.6/21.0/26.1 | 100% | 1:50 5.9/5.6/1.9; 1:100 13.5/18.8/14.5; 1:200 23.9/19.9/12.3; 1:500 26.6/21.0/26.1 | 62% | 0.9460 → 0.9460 | none |
| `presenter-at-flipchart` | 1:50 15.0/13.1/14.6; 1:100 22.5/28.6/18.8; 1:200 30.0/37.5/24.9; 1:500 31.7/31.6/22.5 | 100% | 1:50 9.4/8.4/5.6; 1:100 22.5/15.9/18.8; 1:200 30.0/37.5/24.9; 1:500 31.7/31.6/22.5 | 75% | 0.9465 → 0.9465 | none |
| `schoolchild-with-backpack` | 1:50 7.5/15.0/15.0; 1:100 22.8/18.8/18.8; 1:200 15.2/40.4/21.4; 1:500 25.8/40.5/22.9 | 100% | 1:50 7.5/9.4/6.2; 1:100 15.0/18.8/18.8; 1:200 15.2/40.4/21.4; 1:500 25.8/40.5/22.9 | 67% | 0.9227 → 0.9227 | none |
| `seated-office-worker` | 1:50 13.3/11.9/3.8; 1:100 15.0/30.0/7.5; 1:200 27.5/29.6/31.4; 1:500 19.9/27.6/18.4 | 100% | 1:50 10.1/9.4/3.8; 1:100 15.0/11.9/7.5; 1:200 27.5/29.6/31.4; 1:500 19.9/27.6/18.4 | 67% | 0.9334 → 0.9334 | none |
| `sleeping-person` | 1:50 15.0/12.6/9.4; 1:100 23.7/20.2/3.8; 1:200 30.0/23.7/27.0; 1:500 30.0/21.9/7.5 | 100% | 1:50 9.4/10.1/9.4; 1:100 22.5/20.2/3.8; 1:200 30.0/23.7/27.0; 1:500 30.0/21.9/7.5 | 75% | 0.9519 → 0.9519 | none |
| `standing-phone-user` | 1:50 14.6/13.3/12.6; 1:100 8.4/30.0/14.1; 1:200 32.9/27.2/15.9; 1:500 13.2/33.6/10.0 | 100% | 1:50 3.8/10.9/6.8; 1:100 8.4/11.3/14.1; 1:200 32.9/27.2/15.9; 1:500 13.2/33.6/10.0 | 72% | 0.9536 → 0.9536 | none |
| `sunbather-on-towel` | 1:50 9.4/15.0/9.6; 1:100 23.7/25.6/3.8; 1:200 10.1/14.1/7.2; 1:500 10.2/7.9/10.2 | 100% | 1:50 9.4/11.3/9.6; 1:100 7.5/14.1/0.0; 1:200 10.1/14.1/7.2; 1:500 10.2/7.9/10.2 | 75% | 0.9207 → 0.9483 | none |
| `surveyor-with-total-station` | 1:50 15.0/13.1/13.5; 1:100 26.5/23.7/15.5; 1:200 29.8/42.7/21.6; 1:500 40.9/39.2/36.5 | 100% | 1:50 6.8/7.7/8.0; 1:100 15.0/15.5/15.5; 1:200 29.8/42.7/21.6; 1:500 40.9/39.2/36.5 | 71% | 0.9409 → 0.9409 | none |
| `teenager-with-headphones` | 1:50 14.6/13.3/10.1; 1:100 8.4/30.0/20.1; 1:200 32.8/26.5/20.4; 1:500 9.1/23.3/8.0 | 100% | 1:50 11.3/9.4/6.8; 1:100 8.4/13.5/20.1; 1:200 32.8/26.5/20.4; 1:500 9.1/23.3/8.0 | 75% | 0.9391 → 0.9391 | none |
| `tennis-player` | 1:50 15.0/13.1/11.3; 1:100 21.2/28.6/24.8; 1:200 18.8/28.1/15.5; 1:500 19.8/38.2/18.6 | 100% | 1:50 9.6/9.4/9.4; 1:100 18.8/18.8/17.5; 1:200 18.8/28.1/15.5; 1:500 19.8/38.2/18.6 | 64% | 0.9419 → 0.9419 | none |
| `tour-guide` | 1:50 11.9/12.0/4.2; 1:100 30.0/29.3/29.3; 1:200 27.0/33.5/35.3; 1:500 31.7/26.2/24.8 | 100% | 1:50 10.9/9.4/4.2; 1:100 20.2/11.3/21.9; 1:200 27.0/33.5/35.3; 1:500 31.7/26.2/24.8 | 73% | 0.9241 → 0.9305 | none |
| `traveller-with-rolling-suitcase` | 1:50 14.6/15.0/14.6; 1:100 13.5/22.5/22.8; 1:200 16.1/35.9/27.4; 1:500 25.9/35.9/28.6 | 100% | 1:50 9.4/10.1/11.3; 1:100 13.5/22.5/18.8; 1:200 10.2/35.9/27.4; 1:500 25.9/35.9/28.6 | 75% | 0.9667 → 0.9706 | none |
| `waiter-with-tray` | 1:50 13.7/15.0/15.0; 1:100 15.5/30.0/23.4; 1:200 47.2/41.1/36.0; 1:500 44.5/49.3/33.9 | 100% | 1:50 9.4/11.3/5.3; 1:100 13.5/15.0/14.9; 1:200 22.2/28.2/20.3; 1:500 44.5/49.3/33.9 | 75% | 0.9276 → 0.9276 | none |
| `walking-commuter` | 1:50 3.8/15.0/11.9; 1:100 15.0/18.8/13.9; 1:200 7.0/42.2/18.8; 1:500 22.3/35.2/26.6 | 100% | 1:50 3.8/9.6/5.9; 1:100 15.0/18.8/13.9; 1:200 7.0/42.2/18.8; 1:500 22.3/35.2/26.6 | 70% | 0.9500 → 0.9500 | none |
| `waving-person` | 1:50 12.6/15.0/9.4; 1:100 26.5/30.0/20.5; 1:200 35.0/34.3/19.6; 1:500 41.2/35.1/20.7 | 100% | 1:50 9.4/10.1/7.7; 1:100 15.5/19.1/6.5; 1:200 35.0/34.3/19.6; 1:500 41.2/35.1/20.7 | 67% | 0.9259 → 0.9259 | none |
| `worker-with-jackhammer` | 1:50 14.3/15.0/15.0; 1:100 26.3/22.5/25.9; 1:200 50.9/23.0/22.5; 1:500 23.0/43.7/22.9 | 100% | 1:50 10.9/10.9/10.6; 1:100 18.8/15.9/22.2; 1:200 10.3/23.0/11.7; 1:500 23.0/43.7/22.9 | 74% | 0.9281 → 0.9476 | none |
| `worker-with-pallet-jack` | 1:50 7.7/15.0/15.0; 1:100 19.1/18.8/15.0; 1:200 50.3/13.7/21.2; 1:500 11.0/19.4/24.5 | 100% | 1:50 7.7/4.2/11.3; 1:100 19.1/18.8/15.0; 1:200 22.5/13.7/21.2; 1:500 11.0/19.4/24.5 | 75% | 0.9867 → 0.9879 | none |

## 3. What was finished by hand in this session

### `cyclist`: the check CLI failed, the cause was the clip `brake-and-stop`

- Finding (`D/residual.ts`, the same evaluation and structure solve as the check CLI): `clip brake-and-stop@0.000: force residual -1.33e+4 N`. The d'Alembert force at 0 s was -13 987 N on 83.2 kg; the tyres can hold 655 N (friction 0.8).
- Cause: the clip keys the travel of the bicycle on the bone `bicycle-travel` (added by 26/12/02 NATURAL-MOTION, `human-wheel-secondary.ts`, which ran `validateAsset` only) with the ease `smooth`. That ease is a Catmull-Rom segment whose tangent at the first key of a clip that does not loop is zero. The bicycle therefore stood still at 0 s and reached 4 m/s within the first tenth of a second. The silhouette refit never touched the clip; the failure is in the committed file.
- Fix, in the asset and not in a rule (`D/brake.py`, a text edit of the clip only, written as a trial copy and landed by `D/land.sh`): the first key eases `linear`, and both wheels and the travel are re-keyed. The bicycle enters at the speed of `pedal-cycle` (4.272566 m/s, 72° of wheel per 0.1 s as in that clip), rolls at it through the keys 0, 0.1 and 0.2 s, which lie on one line so the speed is continuous where the linear key meets the smooth ones, and slows evenly (3.05 m/s²) to rest at 1.6 s. Distance 3.845 m instead of 3.416 m (wheel 1.8 turns, joint range 4 m); both descriptions (en, de) state it. Limb keys are untouched. 51 lines of the file differ, all inside the clip.
- Proof: residual above the tolerance at 0 of 9, 0 of 17 and 0 of 33 times of the clip (before: 1, 2, 3); the d'Alembert force rises from 0 to about 250 N (314 N at most) and stays there. Check CLI ✓, guard unchanged (the drawing was not touched), full proof chain on the new digest in the table.
- File: `de6ca618fb8a2629` → `821be65e32bd1182` (5 283 274 bytes), 2026-12-12 18:43.

### `cyclist`: the clip `pedal-cycle` at 17 and 33 times

- Finding: about 35 N of force residual at 0.25 s and every half second after it when the clip is sampled at 17 or 33 times; the 9 times of the check CLI miss it. The d'Alembert force there was 810 N against the 775 N the rear tyre holds.
- Cause: the clip did not loop and eased `linear` between keys 0.025 s apart. Every limb changed speed in a step at each key, and the solve measures acceleration across 1/240 s each side of a time, so at a key it read six times the real acceleration. The pedal and wheel phases and the arm and trunk motion are sound.
- Fix (`D/pedal.py`, a text edit of the clip only, no key value changes): the clip loops and every key eases `smooth`, as `push-cycle` of `wheelchair-user` does. Its last key already repeated the first up to whole turns of cranks, pedals and wheels, so the tangents wrap and speed is continuous across every key and across the turn.
- Proof (`D/clips.sh`): all three clips have 0 times above the tolerance at 9, 17 and 33 times, `brake-and-stop` included. Check CLI ✓, full proof chain on the new digest (matrix 402 s with the faster engine, 112 `ok`, 140 `group-drift`, 0 fail).
- Style renditions (`D/styles.ts`): goofy, aquarell, manga, futuristic and retro each have 0 issues of `validateRendition` and draw `pedal-cycle` and `brake-and-stop` at 17 times, four scales and three views (408 drawings each) without an error, an unavailable view, an empty or a non-finite scene.
- File: `821be65e32bd1182` → `bff4b123d36645f2` (5 283 273 bytes), 2026-12-12 20:04.

### The clips of the other 33 people at 17 and 33 times

`D/clips.sh "17 33"` ran `D/residual.ts` on every clip of the 33 others. 30 are clean. Three exceed the tolerance of the check CLI at times its 9 samples do not reach; none was changed, because each needs its gait re-keyed, not a clear single edit:

| Person | Clip | Times above (17 / 33) | What the solve shows |
| --- | --- | --- | --- |
| `parent-with-stroller` | `push-walk` | 2 / 4 | Around both double supports (0.06, 0.08, 0.48, 0.51 s) the d'Alembert force reaches 1.1 to 2.0 kN on 89 kg against 300 to 360 N of friction at the one active foot. The planted root hands over between the feet within 0.09 s; a step that is a few centimetres longer than the advance gives this. |
| `walking-commuter` | `walk-cycle` | 2 / 2 | At 0.375 and 0.975 s, 3 ms after the heel leaves, only the ball carries (324 N) while the body slows with 405 N: 114 and 129 N more than friction 0.9 holds. |
| `pregnant-person` | `waddle-walk` | 2 / 4 | Quasi-static, heel and ball of one foot active at 0.41, 0.45, 1.02 and 1.06 s (heel-off), 7 to 60 N unbalanced in both directions. |

`jogger` `run-cycle` showed residuals in the first scan only because the first `residual.ts` counted the flight phases; the clip declares them ballistic and the check CLI does not count them. `residual.ts` now follows the check there and the clip is clean at 17 and 33 times.

### The two pending ops

`traveller-with-rolling-suitcase` and `worker-with-jackhammer` were in `🧰️refit-C/ops-next` at the audit. They are on disk: `D/applied.sh` applies `D/ops/<id>.json` once more to the catalog file and gets the catalog file byte for byte, for these two and for the eight other people with ops in `D/ops`. `ops-next` is empty. Both have the complete proof on that digest (75.00 % and 74.05 %).

### `worker-with-pallet-jack` and `person-carrying-ladder`

Both were in no lane's proof. Both are in the table with the complete chain on today's digest: 75.00 % each (before the ticket 100 %), check CLI ✓, matrix 0 fail.

## 4. The matrix: where its time went, and the cache

- Measured with timers (`D/hot.ts`), because the CPU profiler of bun (`--cpu-prof-md`) grew to 4.2 GB on one person inside a 500 MB grant and was stopped; do not use it on this machine.
- Finding: `renderSubject` of `S/🧪️tests/🧰️support/🔭️multiview-coverage/🟦️.ts` called `resolveViews` once per mode and language of a subject (14 calls). Every call built a fresh `drawingsOf`, so the same pose at the same scale was evaluated, its analysis solved and its shapes prepared 14 times. `drawingsOf` of `S/🔨️modules/🔭️multiview/🟦️.ts` is the cache made for exactly this caller; its contract says every drawing equals the one `resolveViews` returns.
- `hot.ts`, `worker-with-pallet-jack` 1:50, 8 of 143 subjects, 84 drawings of three views: 6.5 s as it was, 1.0 s through one `drawingsOf` per subject (6.2 times faster), all 84 scenes the same JSON.
- Change (3 lines of that file): `renderSubject` makes one `drawingsOf(asset, subject.query)` and asks it for every mode and language.
- Identical output for one person (`D/profile.sh`, the asset process of the matrix alone): `worker-with-pallet-jack` 218 s before, 56 s after (3.9 times faster); the two records `cells/worker-with-pallet-jack.json` have the same 252 cells, value for value; the only field that differs is `seconds`. Largest process 469 MB after (about 370 MB before), so a grant of 600 MB per matrix process.
- Second person, the one written today: `cyclist` 1977 s in its proof (old engine), 377 s after (5.2 times faster), 562 MB; the same counts, 112 `ok` and 140 `group-drift` of 252, 0 fail. The record of the proof run was not kept, so this one is compared by counts and not cell for cell.
- Consequence for the 34: none needs a matrix run now. If one is written again: guard and check CLI while modelling (`D/table.sh`, about one minute), the matrix once at the end (`D/prove.sh`), up to three people side by side, each in its own grant of 600 MB.
- `🧊️model-catalog` is another path: per asset it runs `auditGeometry`, `exportModels` and `auditFiles` (tessellation and the written file set); it does not call `resolveViews`, so this cache does not reach it. It was not measured here.

## 5. Not done, and observations

- Whole-catalog suites were not run in this session (the coordinator schedules them once). The last run of `🧊️catalog-silhouette` by this lane (14:17, native route, `GEN/final/suite-catalog-silhouette-native.log`) failed in two scenarios, neither on one of the 34 people: `asset-agreement` on `dairy-cow` 1:50 elevation (boundary distance 18.56 mm) and `body-listing` on two houses that are not in its expected list (`courtyard-pool-house`, `slope-cantilever-house`). `every-pose`, `cut-faces`, `member-widths` and `catalog-found` passed.
- `🧊️model-catalog` narrowed to the 34 people last passed at 10:51 (repo route, long level) before the cyclist was written; it was not run again after the two clip edits (the first changes clip keys, the second makes `pedal-cycle` loop), because the coordinator schedules the suites.
- The three gait clips of the table in section 3 (`parent-with-stroller` `push-walk`, `walking-commuter` `walk-cycle`, `pregnant-person` `waddle-walk`) exceed the force tolerance at 17 and 33 times and pass the check CLI at 9. They are open.
- `cyclist`, clip `brake-and-stop`: the limbs ease linearly through the first tenth of a second and smoothly after it, so their speed has a small step at 0.1 s (the crank turns 29°/s before and 57°/s after). No residual results at any of the sampled times.
- `human-wheel-expected.json` of the closed ticket 26/12/02 NATURAL-MOTION still states 3.416 m for the braking distance. Only that ticket's own `human-wheel-travel-replay.ts` reads it; no test of the repo does, so it was left alone.
- The reported matrix tiers (`group-drift`, `range-end`) of section 2 remain as they are.
- The ticket is not closed. `GEN` (logs) is still there for the coordinator's suites and must be deleted at the close.

## 6. Changed files

- Catalog: `C/👤️humans/cyclist/🔣️.json` (clips `brake-and-stop` and `pedal-cycle` only).
- Suite engine: `S/🧪️tests/🧰️support/🔭️multiview-coverage/🟦️.ts` (`renderSubject`, one `drawingsOf` per subject). No other catalog file was written in this session; the 33 others have the digests of the table.
- Tools added in `D`: `table.sh`, `final.py`, `residual.ts`, `brake.py`, `try-file.sh`, `applied.sh`, `diag.sh`, `cyclist.sh`, `cyclist-land.sh`, `hot.ts`, `hot.sh`, `profile.sh`, `pedal.py`, `styles.ts`, `clips.sh`, `cyclist2.sh`, `round2.sh`.
- Reports: this file and `T/📝️fable-refit.md` (T = `26/11/29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END`).

## 7. Commands

```
zsh D/q.sh 1100 12000 table-1 D/table.sh $(cat D/people.txt)     # exit 0, 813 MB, 34 × 6 of 6 except cyclist 5 of 6
zsh D/q.sh 900 3000 diag-1 D/diag.sh                             # residuals before and after, applied.sh: 10 × same bytes
zsh D/q.sh 1100 6000 cyclist-land D/cyclist-land.sh              # try-file, land, table, residuals, prove
zsh D/q.sh 500 900 hot-1 D/hot.sh worker-with-pallet-jack 50 8     # 6.5 s against 1.0 s, 84 scenes the same
zsh D/q.sh 500 1500 record-before D/profile.sh before worker-with-pallet-jack   # 218 s
zsh D/q.sh 500 1500 record-after D/profile.sh after worker-with-pallet-jack     # 56 s, same 252 cells
zsh D/q.sh 700 2400 cyclist2 D/cyclist2.sh                       # trial copy of pedal.py: clips clean at 9, 17, 33; five styles clean
zsh D/q.sh 700 9000 round2 D/round2.sh                           # land, prove 9 of 9, clips and styles of the written file, clips of the 33 others
python3 D/final.py GEN D/people.txt C/👤️humans                    # the table of section 2
python3 D/report.py                                              # before → now and the IoU per view
```
