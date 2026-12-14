# 📝️ Lane `fable-refit` (2026-12-12)

Full report: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧾️refit-final.md`.

## Summary

- **34 of 34 people proven** on the catalog file of this moment: every silhouette-guard distance check at most 75 % of its limit (unrounded), check CLI ✓, full proof chain (gate, scan, guard, `validateAsset`, sweep, check CLI, matrix 0 fail) on the same digest. Needs refit: none. Needs proof only: none.
- One asset was written today: `cyclist`. Its check CLI failed on the clip `brake-and-stop` (13 kN force residual at 0 s: the travel of the bicycle started from rest because the ease `smooth` has a zero tangent at the first key). The clip now enters at the speed of `pedal-cycle` and slows evenly to rest; 0 residuals at 9, 17 and 33 times.
- `cyclist` `pedal-cycle` had a force residual of about 35 N at 17 and 33 samples: linear keys 0.025 s apart made every limb change speed in steps, which the solve read as six times the real acceleration. The clip now loops with smooth keys (no key value changed); all three clips are clean at 9, 17 and 33 samples, the five style renditions draw both riding clips without a problem, and the asset is re-proven (`bff4b123d36645f2`).
- The two pending ops (`traveller-with-rolling-suitcase`, `worker-with-jackhammer`) are on disk byte for byte; `worker-with-pallet-jack` and `person-carrying-ladder` have the complete proof.
- No rule, tolerance or assertion was changed. No whole-catalog suite was run. The ticket is not closed.

## For the tests lane: the matrix was slow because of repeated work

- `renderSubject` of `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🔭️multiview-coverage/🟦️.ts` called `resolveViews` once per mode and language of a subject (14 calls); each call built a fresh `drawingsOf`, so the same pose and scale was evaluated, solved and prepared 14 times.
- It now makes one `drawingsOf(asset, subject.query)` per subject (3 lines). `worker-with-pallet-jack`: 218 s before, 56 s after, the same 252 cells value for value (only `seconds` differs). `cyclist`: 1977 s before, 377 s after, the same counts.
- A matrix process peaks at 470 to 560 MB with the shared state: grant 600 MB each, up to three side by side.
- `🧊️model-catalog` does not go through `resolveViews`: per asset it runs `auditGeometry`, `exportModels` and `auditFiles`. This cache does not reach it and I did not measure it. Any caller that loops `resolveViews`, `resolveViewpoints` or `resolveDrawing` over modes, languages or scales for one query has the same repeated work and the same fix.
- Do not use `bun --cpu-prof-md` here: it grew to 4.2 GB on one person. `🧰️refit-D/hot.ts` in the REFIT ticket measures with timers.

## The 34 people

| Person | File (sha-256) | Largest share of a distance limit | Check CLI | Proof chain | State |
| --- | --- | --- | --- | --- | --- |
| `barista` | `8d7dc7ed0524ddbd` | 75.00 % | ✓ | 9/9 | proven |
| `basketball-player` | `5b09ebe6e027e8a4` | 75.00 % | ✓ | 9/9 | proven |
| `construction-worker-with-shovel` | `0592c1de83074853` | 75.00 % | ✓ | 9/9 | proven |
| `courier-with-hand-truck` | `7b19fb23f147cd6b` | 75.00 % | ✓ | 9/9 | proven |
| `cyclist` | `bff4b123d36645f2` | 75.00 % | ✓ | 9/9 | proven |
| `jogger` | `609751d0e69ed08b` | 75.00 % | ✓ | 9/9 | proven |
| `leaning-person` | `629c0ea13988efe8` | 72.89 % | ✓ | 9/9 | proven |
| `parent-with-stroller` | `a8d288b41caf8e71` | 75.00 % | ✓ | 9/9 | proven |
| `person-carrying-ladder` | `37b1ced8ed4d6f70` | 75.00 % | ✓ | 9/9 | proven |
| `person-checking-watch` | `aa335e479a59ac52` | 75.00 % | ✓ | 9/9 | proven |
| `person-hanging-laundry` | `198b9757dd7f4e6a` | 75.00 % | ✓ | 9/9 | proven |
| `person-stretching` | `31dfbbd91ad2867a` | 75.00 % | ✓ | 9/9 | proven |
| `person-sweeping` | `e2e731c18cfbb740` | 75.00 % | ✓ | 9/9 | proven |
| `person-with-guide-dog` | `1a40e2dd2a1bf104` | 75.00 % | ✓ | 9/9 | proven |
| `person-with-white-cane` | `569e5f7bfeed2797` | 70.71 % | ✓ | 9/9 | proven |
| `photographer-with-camera` | `227fc8af1dc4241c` | 70.90 % | ✓ | 9/9 | proven |
| `picnicker-sitting-on-ground` | `13e1f7c3eb0e7311` | 72.89 % | ✓ | 9/9 | proven |
| `pregnant-person` | `9f23d1a7b077d073` | 62.50 % | ✓ | 9/9 | proven |
| `presenter-at-flipchart` | `d81cc2fb743c957e` | 75.00 % | ✓ | 9/9 | proven |
| `schoolchild-with-backpack` | `6b91f92c2b88897d` | 67.41 % | ✓ | 9/9 | proven |
| `seated-office-worker` | `22d3a7c7b9ea413e` | 67.31 % | ✓ | 9/9 | proven |
| `sleeping-person` | `868ecb96a85281ca` | 75.00 % | ✓ | 9/9 | proven |
| `standing-phone-user` | `182f87ea9742ae47` | 72.89 % | ✓ | 9/9 | proven |
| `sunbather-on-towel` | `ea399647fc4a671e` | 75.00 % | ✓ | 9/9 | proven |
| `surveyor-with-total-station` | `36049fe0db5a86b5` | 71.14 % | ✓ | 9/9 | proven |
| `teenager-with-headphones` | `bff75c811cc1ca09` | 75.00 % | ✓ | 9/9 | proven |
| `tennis-player` | `bdbc483b0ae37073` | 63.74 % | ✓ | 9/9 | proven |
| `tour-guide` | `764795e0fe0a4ede` | 72.89 % | ✓ | 9/9 | proven |
| `traveller-with-rolling-suitcase` | `0e30813c6e1d6d35` | 75.00 % | ✓ | 9/9 | proven |
| `waiter-with-tray` | `2f4cd97ce79fc0bc` | 75.00 % | ✓ | 9/9 | proven |
| `walking-commuter` | `962324145e66ae8e` | 70.41 % | ✓ | 9/9 | proven |
| `waving-person` | `0da3594213368459` | 67.31 % | ✓ | 9/9 | proven |
| `worker-with-jackhammer` | `c3f521ce39076ab9` | 74.05 % | ✓ | 9/9 | proven |
| `worker-with-pallet-jack` | `95a75297369c26e3` | 75.00 % | ✓ | 9/9 | proven |

## Left for the coordinator

- Whole-catalog `🧊️catalog-silhouette`: its last run (14:17) failed on `dairy-cow` 1:50 elevation (`asset-agreement`) and on two houses missing from the expected list of `body-listing`; neither is one of the 34.
- Clips of the other 33 people at 17 and 33 samples: 30 clean. Three gait clips exceed the force tolerance there and pass the check CLI at 9; none was changed, each needs its gait re-keyed: `parent-with-stroller` `push-walk` (1.1 to 2.0 kN of inertia around both double supports against about 300 N of friction), `walking-commuter` `walk-cycle` (114 and 129 N short just after heel-off at 0.375 and 0.975 s), `pregnant-person` `waddle-walk` (7 to 60 N unbalanced at heel-off, quasi-static).
- `human-wheel-expected.json` of the closed ticket 26/12/02 NATURAL-MOTION still states 3.416 m; only that ticket's own replay script reads it, no live test, so it was left alone.
- Matrix cells in the reported tiers (`group-drift`, `range-end`) are listed per person in the full report; none fails.

## Changed files

- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/cyclist/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🔭️multiview-coverage/🟦️.ts`
- REFIT ticket: `🧾️refit-final.md`; in `🧰️refit-D`: `table.sh`, `final.py`, `residual.ts`, `brake.py`, `try-file.sh`, `applied.sh`, `diag.sh`, `cyclist.sh`, `cyclist-land.sh`, `hot.ts`, `hot.sh`, `profile.sh`, `pedal.py`, `styles.ts`, `clips.sh`, `cyclist2.sh`, `round2.sh`
- This file.
