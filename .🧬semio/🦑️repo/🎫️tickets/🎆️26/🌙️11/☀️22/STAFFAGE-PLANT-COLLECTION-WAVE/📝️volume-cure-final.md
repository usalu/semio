# Volume Cure of the Plant Wave, Final Pass (2026-12-12)

Lane `fable-plants`, second agent (the first one stopped at 11:05 with eleven plants landed and no report). This file is written from the files on disk, not from the first agent's messages.

Status: finished 23:16. All 14 plants are done; nothing of this lane is running.

## Result

All 14 plants: 0 findings as a whole asset, check CLI ✓, silhouette guard 0 failing rows, three-views guard 0 findings, renders looked at.

| Plant | Findings before | Now | Check CLI | Guard | Whole-asset validation | Catalog file, sha-256 and bytes |
| --- | --- | --- | --- | --- | --- | --- |
| european-beech | 9 | 0 | ✓ | ✓ | VALID, 1310 s | 55877cd909d446f7, 11,607,863 |
| horse-chestnut | 7 | 0 | ✓ | ✓ | VALID, 935 s | 53ea93f9d22c0c10, 10,442,659 |
| common-ash | 9 | 0 | ✓ | ✓ | VALID, 662 s | 1df3fefef2bc9694, 8,438,642 |
| norway-maple | 10 | 0 | ✓ | ✓ | VALID, 431 s | bf75f6500b101a26, 7,997,776 |
| sycamore-maple | 9 | 0 | ✓ | ✓ | VALID, 878 s | 1c6c8fa78d20e6be, 8,859,929 |
| field-maple | 8 | 0 | ✓ | ✓ | VALID, 209 s | 4ddf1000b843ae76, 6,475,226 |
| european-larch | 9 | 0 | ✓ | ✓ | VALID, 284 s | 267dcf2a7cab5e95, 4,670,967 |
| norway-spruce | 3 | 0 | ✓ | ✓ | VALID, 1953 s | b469471dec72b0e0, 5,377,411 |
| hawthorn | 9 | 0 | ✓ | ✓ | VALID, 99 s | 510693449050369a, 8,581,059 |
| black-alder | 11 | 0 | ✓ | ✓ | VALID, 350 s | 178b3dede24d3620, 8,755,168 |
| stone-pine | 11 | 0 | ✓ | ✓ | VALID, 128 s | 64de6041711dfbee, 4,224,204 |
| olive-tree | 7 | 0 | ✓ | ✓ | VALID, 117 s | f671c0d43799a064, 2,699,087 |
| rowan | bloated, 30,494,786 B | 0 | ✓ | ✓ | VALID, 768 s | 2a0f6ff51f8dc82a, 8,583,977 |
| tulip-tree | bloated, 25,776,747 B | 0 | ✓ | ✓ | VALID, 2242 s | 5dc9852cb7e47243, 8,396,841 |

"VALID" is the line `VALID file/cand (file as it is): schema 0, validateAsset 0, checkVolumes 0` of `r3-validate.ts --file <candidate> --volumes` (every scale, every measured volume rule, print). "Guard" is `guard.ts`: the silhouette guard and the three-views guard, measured as their suites measure them. The evidence of each plant lies in `🗑️generated/volume-cure/landed/<plant>.{json,check.txt,guard.txt,validate.txt}`; `land.sh` copies a candidate over the catalog file only when all three proofs are newer than the candidate.

Eleven catalog files are byte for byte the proven candidate (same sha-256 as `landed/<plant>.json`). The three others (common-ash, horse-chestnut, european-beech) differ from their proven candidate in one to three English texts only (see "Found by looking"); a deep comparison lists `representations/<scale>/decisions/omitted/en` and nothing else. They were proven again as catalog files: check CLI ✓ and guard ✓ (`CATALOG=1 proof.sh`), and `VALID vegetation/<plant> (catalog file as it is): schema 0, validateAsset 0, checkVolumes 0` for each (`catalog-run/summary.txt`: common-ash 725 s, horse-chestnut 853 s, european-beech 1029 s).

## What This Pass Did

1. Established the state from the catalog files: the sha-256 of 11 catalog files equalled the candidate and the evidence copy in `landed/` (field-maple, olive-tree, norway-spruce, rowan, tulip-tree, norway-maple, european-larch, sycamore-maple, hawthorn, black-alder, stone-pine). Open: common-ash (proven by check CLI and guard, never validated), horse-chestnut and european-beech (check CLI ✗).
2. common-ash: whole-asset validation of the candidate, VALID, landed.
3. horse-chestnut and european-beech: the check CLI failed with `volumes-feature` for the carried twigs (chestnut 1:500: 30 twigs 41 to 45 mm thin, limit 75 mm; beech 1:200: 30 twigs 28.4 to 29.9 mm, limit 30 mm). Cause in `typify.ts`: a twig was widened about the straight line through its two farthest corners, so a bent twig measured wide and was not widened. Cure: every ring of the twig tube (three rings and two cap centres) is widened about its own centre to 1.2 smallest features across its flats. Rebuilt, check CLI ✓, guard ✓, VALID, landed. No rule, tolerance or test was touched.
4. Looked at the renders of all 14 and cured what the look showed in seven plants.

## Found by Looking

Renders: `look.sh` (three views per scale) and `sheet.py` (the four scales of a plant on one sheet), in `🗑️generated/volume-cure/look/<plant>.catalog.sheet.png`, all of the catalog files as they are now.

- norway-maple, sycamore-maple, field-maple at 1:500: the shade core of the crown was painted over the sun masses in front of it and in their tone (a zigzag cone inside the crown). Cause: the scale drew its whole crown as one outline before the cure, so `typify.ts` gave every new outline the depth and tone of that one shape. Cure in `typify.ts`: where the finer scale is typified too, an outline takes its depth (`z`) and `tone` from the outline of the same limb and material there. Rebuilt from the file as it was before the cure (`orig.sh`: `git show` of commit 2dab52f85178, read only); a deep comparison with the file landed before shows only `z` and `tone` of crown outlines at 1:200 and 1:500 changed. Check CLI ✓, guard ✓, VALID, landed again.
- european-larch: the plan differed between the scales (1:200 showed four large sprays over the crown, 1:500 concentric rings in two tones, 1:50 and 1:100 one disc). Same cause, same cure, rebuilt from `try/european-larch-500.json`; only `z` and `tone` at 1:200 and 1:500 changed. The four scales now read as one tree. Check CLI ✓, guard ✓, VALID, landed again.
- common-ash, horse-chestnut, european-beech: the English `omitted` decision said every twig is left out where the German text names the one twig per crown mass that is carried. `typify.ts` now matches `twig`, `twigs`, `shoot`, `shoots`; the five English texts were corrected by hand in the catalog files (ash 1:100, 1:200, 1:500; chestnut 1:500; beech 1:500).

The other seven read as one tree over the four scales: norway-spruce, black-alder, stone-pine, olive-tree, rowan, tulip-tree, and hawthorn with the note below.

## Judgement Notes, Not Cured

- hawthorn 1:500: the crown of 26 masses leaves a small see-through gap in the middle of the elevation and four in the plan that the finer scales do not have. It is within the cross-scale tolerance (375 mm) and passes every rule. Closing it needs a new mass at 1:500 and the whole proof again.
- hawthorn, black-alder (1:500) and common-ash, horse-chestnut, european-beech (every typified scale): some crown outlines of one tone share one depth value, so their overlap is painted in file order. No tone is wrong and nothing shows in the renders. The new rule of `typify.ts` settles it on a rebuild. Not rebuilt: in the three twig carriers wood and crown interleave in depth, so new depths need a look per view.
- european-larch and norway-spruce: the plan paints the lowest tier on top at every scale (one disc). This is the 1:50 drawing as authored, not part of the cure.
- common-ash 1:200 and 1:500 plan: a few carried twigs show beyond the crown outline on one side. stone-pine 1:500 elevation: the limbs are painted over the pads.
- rowan 1:500: ten large masses, visibly coarser than 1:200 (first pass of 12-10), same outline.
- The decision texts of the typified scales say "0 crown masses" and "1 crown masses" (first agent's wording in every typified plant).

## Scripts (`🧰️scripts/volume-cure/`)

- Changed: `typify.ts` (twig rings, depth and tone of coarse outlines, English twig clause), `cure.sh` (typify reads `try/<plant>-orig.json` when it exists, so a cured catalog file is not typified twice), `queue.sh` (verbs `look`, `run`, `catalog-proof`, `catalog-validate`).
- New: `orig.sh` (the catalog file of a plant before the cure, read with `git show`), `inside.sh` (several command lines under one capacity request), `sheet.py` (the four scales of a plant on one sheet).
- `cure.sh` no longer reproduces a plant from the catalog alone: the catalog now holds the cured files. Use `orig.sh <plant>` first. hawthorn, black-alder, olive-tree, stone-pine and european-larch have a step before typify that reads the catalog file; their inputs of this run are kept in `🗑️generated/volume-cure/try/`.

## Commands

Each ran under `repo capacity run --memory=1000`, one at a time.

- Candidate: `crowns-all.sh <plant>` (typify and flatten), `proof.sh <plant>` (check CLI and guard), `validate.sh cand-run <plant>` (whole asset), `land.sh <plant>`.
- Catalog file: `CATALOG=1 proof.sh <plant>`, `CATALOG=1 validate.sh catalog-run <plant>`, `CATALOG=1 look.sh catalog <plant> 50 100 200 500`, `python3 sheet.py <look folder> catalog <plant>`.
- Logs: `🗑️generated/volume-cure/queue-log.txt` (first agent), `queue-log2.txt`, `final-log.txt`, `proof/summary.txt`, `cand-run/summary.txt`, `catalog-run/summary.txt`, `landed/summary.txt`.

## Not Done Here

- Whole-catalog `🧊️catalog-silhouette` and `🧊️model-catalog`: left to the coordinator, as instructed.
- `🗑️generated` is kept because it holds the evidence above; delete it when the ticket closes. The ticket is not closed.
