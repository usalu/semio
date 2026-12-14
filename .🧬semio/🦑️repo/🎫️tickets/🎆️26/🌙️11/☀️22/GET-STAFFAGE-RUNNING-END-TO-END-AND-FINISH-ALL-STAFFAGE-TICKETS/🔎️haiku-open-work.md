# 🔎️ Open Work for Staffage End to End (read-only audit, 2026-12-13)

Read-only audit by the Haiku lane. Nothing was built, tested, checked or committed. The only write is this file. One scratch file made during the audit (`🗑️generated/digests.txt`) was removed again.

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `C` = `S/🗂️catalog`, `W` = `🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END`, `R` = `🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT`, `P` = `🎫️tickets/🎆️26/🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE`, `E` = `🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE`, `H` = `🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`. Ticket folders sit under `.🧬semio/🦑️repo/`.

Type tags: **Fable** = 2D/3D modelling. **Sonnet** = code or execution. **Admin** = close, operator or owner action.

## Summary

- 10 people have a "34 of 34 proven" claim (`R/🧾️refit-final.md`, 2026-12-12) that does not hold on disk: their catalog digests differ from the table. Their ops must be re-applied and re-proved. `cyclist` also lacks its landed fix. This is the biggest finding. The 2026-12-12 `W/🔎️open-staffage-tickets-audit.md` did not read `refit-final.md`, so it treats lane A and B as wholly open.
- Three gait clips (`parent-with-stroller`, `walking-commuter`, `pregnant-person`) still exceed the force tolerance at 17 and 33 samples. The check CLI does not see them.
- `dairy-cow` (1:50 elevation, 18.56 mm against 15 mm) is the only failing row in the catalog silhouette scan that is not excluded. The long `catalog-silhouette` suite has not been re-run since.
- Plants: the 12 open plant files exist with their sizes unchanged. `rowan` (30.5 MB) and `tulip-tree` (25.8 MB) still need `restyle.ts`. Seven candidates need only whole-asset validation. Five need modelling judgement.
- Three architecture components in the ENGINE-NEUTRAL scope miss the IoU gate (`panel-radiator`, `sectional-garage-door`, `spiral-stair`). A scope decision is still needed.
- Long suites: only 8 folders have a long-level result in the run index, and 2 of them fail (`three-views`, `style-schema`). The `three-views` shards 1 to 4 are written but never run.
- House gap items HG-1 to HG-6 are reported applied on 2026-12-12. HG-7 is blocked on a stale script fork.
- Release: a final build is still needed. The browser trial of 12-13 says so. The deploy copy and the commit are owner actions.
- Admin: `EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE` is proven and can be closed (the dev decides). All five tickets are still `"status": "open"`.
- Evidence caveat: 11 people files, 14 plant files and 8 house files all carry the same mtime, 2026-12-13 10:47. This is a replication window, so mtimes say nothing about landing. Use `W/🧰️sync-guard/wave.py` to check for reverted files.

## 1. Proof claims that do not hold on disk (Sonnet, one fix per item)

Method: `shasum -a 256` of each `C/👤️humans/<id>/🔣️.json`, first 16 hex characters, compared with the digest column of `R/🧾️refit-final.md` section 2.

| ID | Asset(s) | What fails | Evidence | Type |
|---|---|---|---|---|
| P-1 | `construction-worker-with-shovel` (disk `c2b08eb0b8f2f8c3`, record `0592c1de83074853`), `jogger` (`fa85e41b7a9dfbe7` / `609751d0e69ed08b`), `leaning-person` (`7d7572c926c205e0` / `629c0ea13988efe8`), `parent-with-stroller` (`f99ed91425efd603` / `a8d288b41caf8e71`), `person-stretching` (`cf4f50cd69c0eff6` / `31dfbbd91ad2867a`), `person-sweeping` (`7f6b2309fe61b721` / `e2e731c18cfbb740`), `sunbather-on-towel` (`d94d28d3c457545d` / `ea399647fc4a671e`), `traveller-with-rolling-suitcase` (`d74d7a936cbbb4bc` / `0e30813c6e1d6d35`), `waiter-with-tray` (`75acbc815fb41e79` / `2f4cd97ce79fc0bc`), `worker-with-jackhammer` (`b29cd97234a6f7b3` / `c3f521ce39076ab9`) | The file on disk is not the file that was proven (guard, check CLI, 9/9 proof chain, matrix). All 10 are the people with ops in `R/🧰️refit-D/ops`, and refit-final says `applied.sh` reproduces them byte for byte. Re-apply the ops, then re-run `D/table.sh` and `D/prove.sh`. | `R/🧾️refit-final.md` section 2 and section 3 "The two pending ops"; `R/🧰️refit-D/ops/*.json` (10 files); disk digests above | Sonnet |
| P-2 | `cyclist` | Disk digest `de6ca618fb8a2629` is the value refit-final records as the state before the `brake-and-stop` fix. The recorded result `bff4b123d36645f2` is not on disk. Without the fix the clip is red at 0 s (d'Alembert force about -1.4e4 N, tolerance 655 N). The `pedal-cycle` loop fix is absent too. Re-land `R/🧰️refit-D/cyclist-land.sh` (or `cyclist2.sh`) and re-prove. | `R/🧾️refit-final.md` section 3 `cyclist` | Sonnet |
| P-3 | `traveller-with-rolling-suitcase`, `worker-with-jackhammer` | Both ops are still in `R/🧰️refit-C/ops-next/` (mtime 12-13 10:39), not applied. Covered by P-1 once the ops are re-applied. Retire `ops-next` after applying, so it cannot be applied twice. | `R/🧰️refit-C/ops-next/*.json` | Sonnet |
| P-4 | 34 people, `C/👤️humans` (whole set) | `model-catalog` and the whole-catalog `catalog-silhouette` (long) were never run on the final files. Last `model-catalog` run for the 34 was 10:51 on 12-12, before the cyclist edits. The long `catalog-silhouette` (14:17 on 12-12) failed on `dairy-cow` 1:50 and on `body-listing` for `courtyard-pool-house` and `slope-cantilever-house`, which are not in its expected list. Fix the expected list as catalog data, not by weakening the assertion. | `R/🧾️refit-final.md` section 5; `S/🧪️tests/🧊️catalog-silhouette` | Sonnet |
| P-5 | `parent-with-stroller` `push-walk`, `walking-commuter` `walk-cycle`, `pregnant-person` `waddle-walk` | Force residual above tolerance at 17 and 33 samples: 1.1 to 2.0 kN on a 300 to 360 N friction limit (stroller, a step too long for the advance); 114 and 129 N over friction (walking-commuter, 3 ms after heel-off); 7 to 60 N (pregnant-person, quasi-static). The 9-sample check CLI passes. Not in the 17-asset list of `W/📝️open-modelling-nature.md` section 1, so not excluded. Same kind of defect: re-key the gait. | `R/🧾️refit-final.md` section 3 table | Fable |

## 2. Silhouette geometry (not excluded rows)

| ID | Asset | What fails | Evidence | Type |
|---|---|---|---|---|
| S-1 | `dairy-cow` 1:50 elevation, pose `standing-chewing` | Boundary distance 0.018562 m against 0.015 m (IoU 0.99729 is fine). Fails the long `asset-agreement` in `catalog-silhouette` (boundary 18.56 mm). The serrated edges on the dark patches and the ring round the head are the cause. Note the conflict: `W/📝️open-modelling-nature.md` section 2 says `dairy-cow` passes in every pose (1:50 elevation 0.0101, `measure-dairy-cow-4.log`). That measure may use a different pose; reconcile before editing. | `W/📝️silhouette-failing-rows.md` first table; `R/🧾️refit-final.md` section 5 | Fable |

Excluded by the brief and not listed: fig-tree and honey-locust rows, and the six house silhouette rows.

## 3. Plants (`STAFFAGE-PLANT-COLLECTION-WAVE`)

Verified on disk: all 12 open files exist (`C/🌳️vegetation/<id>/🔣️.json`), mtime 12-13 10:47 (replication). Their findings are the ones in `P/📝️volume-cure.md` (sum 102). I did not re-run the validators.

| ID | Asset(s) | What fails | Type |
|---|---|---|---|
| L-1 | `european-beech` (9), `horse-chestnut` (7), `common-ash` (9), `norway-maple` (10), `sycamore-maple` (9), `field-maple` (8), `olive-tree` (7) | Candidate passes all cross-scale views. Whole-asset validation not run. `horse-chestnut` alone exceeds 15 min combined. `olive-tree` 1:200 plan is tight (171 vs 172.5 mm). Run the validator per asset under `repo capacity run`. Close on pass; a fail moves the asset to L-2. | Sonnet |
| L-2 | `european-larch` (9), `norway-spruce` (3), `stone-pine` (11) | Larch 1:500 grows from 12 to 99 solids, needs judgement against `volumes-monotonic`. Spruce 1:50 plan misses by 1 mm (110 vs 108.8 mm). Stone-pine `joint-pl-e2` 1:100 is 17.5 mm outside (limit 15), read only. | Fable |
| L-3 | `hawthorn` (9), `black-alder` (11) | Hawthorn: fixed `typify.ts` gap fixes and `cure.sh` never run; `close.ts` for the 1:500 gap never run. Black-alder: needs `--wood '^(stem-3\|limb-[0-9]+)$'`, not run. Run the tools first (Sonnet), then judge what is left (Fable). | Sonnet, then Fable |
| L-4 | `rowan` (30,494,786 B), `tulip-tree` (25,776,747 B) | Still in the pre-restyle state (volume-cure reported 8.7 and 8.4 MB). `restyle.ts rowan tulip-tree` never run. | Sonnet (run), then Fable if the look is wrong |
| L-5 | 51 new plants, `C/🌳️vegetation` | No whole-catalog `catalog-silhouette` run recorded for the plant set. | Sonnet |
| L-6 | host | `sudo killall fseventsd` needed for the capacity queue (operator action, not run). | Admin |
| L-7 | `P` work board | Manifest rows, collections, staffage suite, site build, delete `🗑️generated`, close: the build and suite status and the cleanup are not recorded. | Sonnet, then Admin close |

## 4. ENGINE-NEUTRAL (`ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE`)

| ID | Asset(s) | What fails | Evidence | Type |
|---|---|---|---|---|
| E-1 | `panel-radiator` (elevation IoU 0.468), `sectional-garage-door` (elevation 0.320), `spiral-stair` (elevation 0.687, front 0.732) in `C/🧱️components` | IoU gate missed. The 2D elevation draws parts as open polylines or leaves cavities empty. Scope is open: these are architecture components in the catalog, but the ticket says "every staffage". Dev decision needed, then Fable. | `E/📝️authoring-components.md` lines 17, 18, 21, 30 (mtime 12-11 15:54) | Fable (after scope decision) |
| E-2 | `three-views` (long) | Latest long run exit 1 at 00:01, 930 s, "Original resource loan deadline exhausted" (not an assertion). Shards 1 to 4 (`S/🧪️tests/🧊️three-views-shard-1..4`) are written and have no run in the index. | `W/🗑️generated/sonnet-tests-final/runs/index.txt`; `W/📝️sonnet-tests-final.md` "Three-views long sweep" | Sonnet |
| E-3 | Long suites in general | The run index has a long result for only 8 folders: `flow-exports`, `multiview-sheet`, `lateral-rest`, `axonometric-exports`, `model-batch`, `model-digests` (pass), `three-views` (fail), `style-schema` (fail, excluded see R-3). Many others from the table (for example `model-scales`) have quick results only. | same index (`awk` on `$2=="long"`, latest entry per folder) | Sonnet |
| E-4 | `dwg-format`, `dwg-reopen` cargo tests | Not run. Broker estimates 6144 MiB; host refused 3100 and 1200 MB requests. Wasm-level TS cases pass. | `W/📝️sonnet-tests-final.md` "Red, not fixed" | Admin (memory), then Sonnet |
| E-5 | `framework-3d-js:test` | Repo route not completed (`node` not on PATH). The pinned bun vitest route was used instead. | `W/📝️open-modelling-nature.md` is silent; see ENGINE ticket reopen notes | Sonnet |
| E-6 | React GPU test (`🧪️tests/🔶️gpu`) and one React test (not named) | Skipped. | ENGINE ticket reopen report | Sonnet |
| E-7 | `pregnant-person`, `tour-guide`, `sleeping-person`, `kneeling-gardener` | `lateral-ambiguous` findings listed as "artwork, not touched" in `S/…/catalog-fix.md`. Refit-final says `validateAsset` is OK on the current digests of the first three. Conflict. Run `validateAsset` to decide. | `catalog-fix.md` lines 119; `R/🧾️refit-final.md` section 2 | Sonnet (check), Fable if findings stand |

## 5. House items not excluded (`H`)

| ID | Asset(s) | What fails | Evidence | Type |
|---|---|---|---|---|
| H-1 | `hillside-badminton-house` HG-7: `top-floor-plan` ("Gartenzimmer") and `ground-floor-plan` ("Sauna und Wellness"), de, 1:50 and 1:100 (1:200 legend too) | Names outside ruling 8. Blocked: the author script is the stale fork side (storey names, 5 instead of 10 1:500 drawings, German audit pass missing). Only the two label edits (lines 250 and 252) are in the script. Step 1: reproduce the published JSON from the script, comparing parsed documents (not bytes). Step 2: regenerate, proof, check, publish, `--catalog-only`, re-open the 1:50 and 1:100 plans. The owner merge of the conflicting hunks is needed first. | `H/requests.md` HG-7 status and SCRIPT-DRIFT; `H/reports/house-gap-audit.md` | Sonnet (owner merge first) |
| H-2 | HG-1 `corner-football-house`, HG-2 and HG-3 `courtyard-pool-house`, HG-4 `stacked-box-house`, HG-5 `slope-cantilever-house`, HG-6 `hillside-badminton-house` | Reported applied on 2026-12-12 in the house reports (`corner-football-house.md`, `courtyard-pool-house.md`, `stacked-box-house.md`, `slope-cantilever-house.md`, `hillside-badminton-house.md`). Not re-verified: all 8 house catalog files carry the 12-13 10:47 mtime. Verify with `H/publish.ts <slug> --catalog-only` and the check CLI. | `H/reports/*.md` | Sonnet (verification only) |

## 6. Release (not excluded parts)

| ID | What | Evidence | Type |
|---|---|---|---|
| R-1 | Final release build. The 12-13 browser trial is a trial; the final build must include the open modelling, the compact clip export and the page-title fix (`🗺️routing/🏷️title`, test `🏷️page-title`), then be checked again. Memory 4800 to 6000 MB on a shared 16 GB host. Build route: `repo capacity run --memory=4800 --language=en -- repo run @teaching/staffage-site:build --configuration=release --language=en`. The repo route was blocked on 12-12 by the origin retirement on g1-m03 (`W/📝️sonnet-release-path.md`); resolve that or build on another machine. | `W/📝️browser-check-2026-12-13.md`; `W/📝️release-runbook-2026-12-12.md` sections 1 and 5 | Sonnet (build), Admin (repo lock, free memory) |
| R-2 | Copy dist to the deploy repo and commit/push on `⛳wip` | Owner action, never the agent | `W/📝️release-runbook-2026-12-12.md` section 3 | Admin |
| R-3 | Excluded by the brief, noted only: checker rendition regex, house renditions and manifest styles, and `style-schema` quick and long failures (house goofy renditions with string `provenance.notes`). | `W/📝️sonnet-tests-final.md` line 15 | excluded |
| R-4 | Correction to the 12-12 audit: `check-release-artifact.mjs` does exist, at `H/release/check-release-artifact.mjs` (6015 B, 12-13 04:16). The audit's "not found anywhere in the repo" is wrong. Its checker correctness is still open (see R-3, excluded). | `ls` of `H/release/` | Admin (note only) |

## 7. Admin and bookkeeping

| ID | What | Evidence | Type |
|---|---|---|---|
| A-1 | `EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE` is done. Four proof digests re-computed today match the record: `agave` `e1547f4dac8712cf`, `date-palm` `9000e360bb309146`, `hosta-clump` `4e4977186078a26d`, `bamboo-clump` `55fd0b61a70e70f6`. The ticket's `"status"` is still `open`. Close it (dev's call). | `🎫️tickets/🎆️26/🌙️11/☀️29/EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE/📝️status.md` | Admin |
| A-2 | Ticket statuses: all five staffage tickets are `"status": "open"`. Do not close REFIT, plants or ENGINE until P-1 to P-5, L-1 to L-7 and E-1 to E-7 are settled. | `🎫️ticket.json` of each | Admin |
| A-3 | Delete `🗑️generated` (REFIT `GEN` logs, plant logs) at close, per the ticket rules. | ticket folders | Sonnet (cleanup) |
| A-4 | Replication risk: all 11 people files in P-1 and P-2, 14 plant files and 8 house files carry mtime 12-13 10:47. Run `W/🧰️sync-guard/wave.py` to see whether any were reverted to a former version. This is the cheapest way to decide whether P-1 is a sync effect or an unrecorded edit. | `W/📝️sync-resets-2026-12-13.md` | Sonnet (read-only run) |

## 8. Evidence limits

- Verified on disk today: the 34 people digests (`shasum`), the 12 plant files and their sizes, the EXACT four digests, the existence of the 3 components, `three-views-shard-1..4`, and `H/release/check-release-artifact.mjs`. The `ops-next` contents were checked by listing, not by applying the ops.
- Not verified here: any finding inside a file (validators, check CLI, proofs, renders). These are taken from the reports named in each row, with their dates.
- Reports dated 12-12 and 12-13 were used as written. Where they conflict with disk, the row says so.
