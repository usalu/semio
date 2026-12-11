# Volume Cure of the Plant Wave (2026-12-09/10)

Scope: the 27 plants of PW-01 to PW-09. Measured with the product validator (`r3-validate.ts --volumes`: schema, `validateAsset`, print, every measured volume rule). The run was cut short by the coordinator; this file states what is proven, what is shipped and what is still open.

## Result

| State | Plants | Count |
| --- | --- | --- |
| Shipped in this run, proven 0 / 0 / 0 | tulip-tree, rowan | 2 |
| Cured on 11-29, files unchanged since | english-yew, dawn-redwood, fig-tree, honey-locust | 4 |
| Never had findings, files unchanged | japanese-cherry, saucer-magnolia, crab-apple, ginkgo, sweetgum, red-oak, black-locust, atlas-cedar, italian-cypress | 9 |
| Still open, catalog file untouched | european-beech, norway-maple, field-maple, sycamore-maple, horse-chestnut, common-ash, norway-spruce, european-larch, hawthorn, black-alder, stone-pine, olive-tree | 12 |

Every catalog file is either untouched or proven valid as a whole (schema 0, `validateAsset` 0, `checkVolumes` 0). No half-done asset is in the catalog. The 12 open plants have 0 `validateAsset` issues as before; their findings are volume findings only, which the site build does not throw on.

Not done: the fresh proof run over all 27 catalog files (`findings.sh proof`) was started and stopped after the first plant to free memory. The 13 plants of rows two and three rest on the 11-29 measurement and on unchanged files, not on a rerun against today's engine.

## Before and After

Findings = `checkVolumes` findings of the catalog file. "Before" is the 11-29 baseline (`🗑️generated/volume-findings/base`).

| Plant | Before | After | What was done or what is open |
| --- | --- | --- | --- |
| tulip-tree | 1 (cross-scale 1:500 front) | 0, shipped | 1:500 `shade-3` drawn out upwards to 26.7 m, where the fourth shade mass of 1:200 ends; its three drawings are `body` shapes of that solid. `cure-tulip-tree.ts` |
| rowan | 1 (union volume 1:500 138.7 m³ above 130.9) | 0, shipped | The ten 1:500 crown masses drawn in to 0.965 about their centres; their drawings are `body` shapes of the solids. `cure-rowan.ts` |
| european-beech | 9 | 9, open | Candidate by `typify.ts --twigs ^tw-`: all 9 cross-scale views pass by `pair.ts`. Earlier candidate (v0) had 1 finding left: thermal coverage 1:500 (462.9 m² against 340.1 m², 36 %, limit 30 %). Current candidate not validated as a whole. |
| horse-chestnut | 7 | 7, open | Typified candidate passes all 9 cross-scale views by `pair.ts`; whole-asset validation not run. |
| common-ash | 9 | 9, open | Same; loft twigs supported in `typify.ts`. |
| norway-maple | 10 | 10, open | Same (no twigs). |
| sycamore-maple | 9 | 9, open | Same. |
| field-maple | 8 | 8, open | Same. |
| european-larch | 9 | 9, open | Typified candidate passes all 9 views; 1:500 grows from 12 to 99 solids, to be judged. Not validated. |
| norway-spruce | 3 | 3, open | Typified 1:100 passes elevation and front, and 1:200, 1:500 still pass against it; with the old tiers kept the plan missed by 1 mm (110 against 108.8), so the tiers of 1:50 are carried. Not validated. |
| hawthorn | 9 | 9, open | Candidate (top mass of 1:50 widened 1.58 times to close the crown, then typified) validated: 1 `validateAsset` (region `branch-bark` undrawn at 1:500) and 7 volume findings, see below. |
| black-alder | 11 | 11, open | Centres of mass of `fol-12` and `fol-11` moved into their foliage (`cure-mass.ts`), then typified: all members inside the body at every scale by `cover.ts`, all 9 views pass. Not validated. |
| stone-pine | 11 | 11, open | `cure-stone-pine.ts` candidate: members inside at 1:50, 1:200, 1:500; cross-scale 200 and 500 pass. Open: 1:100 `joint-pl-e2` 17.5 mm outside (limit 15). Not validated. |
| olive-tree | 7 | 7, open | `cure-olive.ts` candidate (spur member 0.64 m): members inside at 1:200, 64 olive clusters joined, butt on the ground, trunk bark 8.57 m². 1:200 plan against 1:100 is at 171 mm against 172.5, tight. Not validated. |

## What the Hawthorn Candidate Showed

These are the gaps of `typify.ts` that every typified plant is likely to share:

1. `region-undrawn`: the new crown shapes drop the `regions` list of the shapes they replace. Carry `regions` over.
2. `volumes-connected`: masses that hung on omitted neighbours or on limbs the scale no longer has (1:100 and 1:200 `s7-*` 18 to 24 mm; 1:500 crown 450 mm off the trunk). Needed: a join step for loose masses, and at 1:500 the limbs (`--twigs ^limb-`).
3. `volumes-structure-coverage` 1:500: `member-limb-4` 99.8 mm outside in plan. Same cause, limbs missing in the body.
4. `volumes-thermal-coverage` 1:100: outlets stand 20.9 mm outside the new body box. Outlets must be moved onto the typified crown.
5. `volumes-silhouette` 1:100 plan: p95 75 mm (limit 60) by the validator, while `sil.ts` measures IoU 0.998 and p95 0; unexplained.

## Scripts

All in `🧰️scripts/volume-cure/`, run with the pinned bun through `run.sh` (one capacity request each).

- `findings.sh <label> [plant...]`: findings of the catalog files of the 27 plants (`plants.txt`).
- `validate.sh <label> <plant>`: whole-asset validation of a candidate, or of the catalog file with `CATALOG=1`.
- `pair.ts`, `pairs.sh`: cross-scale measure per view with PNG. `sil.ts`: body against its own drawing. `cover.ts`: members outside the body. `lobes.ts`: world boxes of solids. `draw.ts`, `look.sh`: plain render of the drawings.
- `typify.ts`, `crowns.sh`, `crowns.txt`: coarse crown from the next finer one, drawings as `body` shapes, decisions rewritten. The `--in` paths in `crowns.txt` for hawthorn and black-alder point at intermediate files that must be made first (`settle.ts hawthorn --scale 50 --ids top --widen`; `cure-mass.ts black-alder fol-12`, then `fol-11`).
- `cure-tulip-tree.ts`, `cure-rowan.ts` (shipped); `cure-olive.ts`, `cure-stone-pine.ts`, `cure-mass.ts`, `settle.ts` (candidates only).

Candidates and tool output were deleted with `🗑️generated/volume-cure`; every candidate is reproduced by its script from the catalog file.

## Changed Catalog Files

- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/tulip-tree/🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/rowan/🔣️.json`

## Second Pass (2026-12-10): the Gaps of `typify.ts` Closed, Proof Blocked by Host Memory

Scope of this pass: close the five gaps above in the shared script, prove it on hawthorn, roll it out to the other typified crowns, then stone-pine and olive-tree.

### State

Nothing landed in this pass: no catalog file was written, so every catalog file is as valid as it was. The script changes below are written and parse, but **none of them has run yet**. From 01:20 on the host admitted no capacity request at all, not even one of 250 MB: `repo capacity status` showed 2.8 to 3.5 GB available under a floor of 3.3 GB (spare −0.1 to −1.6 GB), `fseventsd` alone held 7.8 GB (the warden asks for `sudo killall fseventsd`, which needs administrator rights), swap grew from 1.6 to 5.9 GB, and the 900 MB request of the hawthorn typify run waited in the queue behind two requests of another ticket for 50 minutes without being admitted and was then withdrawn. A whole-asset proof needs 2.2 GB per plant; the host stated that it could give 0.9 GB at most even with every managed run ended. The one run that did finish before that (hawthorn with the old script, 222 s) is the baseline of the table.

| Plant | Before | After | State |
| --- | --- | --- | --- |
| hawthorn | 9 | 9, open | Candidate of the first pass reproduced (masses 175 → 135 → 101 → 25). The run with the fixed script never started. |
| european-beech, horse-chestnut, common-ash, norway-maple, sycamore-maple, field-maple, black-alder, norway-spruce, european-larch | 9, 7, 9, 10, 9, 8, 11, 3, 9 | unchanged, open | Not run. `crowns.txt` holds their arguments; black-alder at 1:500 lacks `stem-3`, `leader` and the thirteen limbs in its body (they are thermal solids and members of their own), so it needs `--wood '^(stem-3|limb-[0-9]+)$'` (the leader, 60 mm, is below the 75 mm feature of 1:500). |
| stone-pine | 11 | 11, open | Not run. See "Stone Pine" below for the reading of the 17.5 mm. |
| olive-tree | 7 | 7, open | Not run; the candidate of `cure-olive.ts` still waits for its whole-asset validation. |

### What Was Changed in the Scripts

`typify.ts` (each change answers one of the five gaps):

1. **Regions** (gap 1). After a view is rebuilt, every thermal region that the replaced shapes named (`region` or `regions`) and that no shape of the view names any more is named by the first crown outline (`regions: [own, ...lost]`), and the `overlays` decision says so.
2. **Loose masses** (gap 2). After faceting, the body is grouped exactly as `volumes-connected` groups it (`partsOf`, `touchingGroups`, `partGap` of the product, contact tolerance 0.2 features). Every group that neither is the largest nor stands on the ground is joined: the faceted mass of the pair with the smallest gap is drawn out on the half that faces the other solid (the way `settle.ts` does it) until the two overlap by the contact tolerance; its far half, and with it the outline, stays. Gaps above the typify tolerance (5 features) are not bridged but reported as `STILL HANGING` in the report line, because such a gap means wood is missing, not that a mass shrank.
3. **Wood the scale left out** (gaps 2 and 3). New `--wood <regex>`: the wood solids of the finer scale with a matching id that the scale lacks and that are at least one smallest feature thick are carried into the body; their thermal entry becomes the reference of the finer scale (a thermal solid of its own with the same id, or of the same bone, region and kind, is dropped for it), and every view draws them as a `body` shape like the finer scale's outline of that bone, under the crown. For hawthorn at 1:500 these are the seven limbs (115 to 190 mm thick against a feature of 75 mm): the crown then hangs on its limbs, the limb members lie in the body, and `branch-bark` is drawn by its own shapes.
4. **Outlets** (gap 4). A transpiration outlet (a thermal solid of its own that carries the tag of an emitter) whose centre lies in no crown mass is moved onto the nearest point of the crown surface (its `transform.translation`, in the frame of its bone). The faceting also takes the six world axis directions as corner directions, so a faceted mass keeps the full extent of the mass it comes from and the body box does not shrink by the faceting.
5. **Plan silhouette** (gap 5), explained by reading the rule, not yet measured: `volumes-silhouette` (`measureView`) compares the body with every `body`, `detail` and `glazing` shape, and it inks unfilled outlines and open strokes with their pen; `sil.ts` compares the filled shapes only, hence its p95 of 0. Hawthorn 1:100 keeps 25 (plan), 36 (elevation) and 31 (front) unfilled `detail` arcs `arc-*` on its foliage bones, drawn along the lobes of the old crown; typify only removed `texture` strokes outside the new crown, so the arcs that now lie outside it are ink outside the body. Typify now treats the unfilled `detail` and `texture` strokes of a bone that carries only crown masses like leaf strokes: kept when they lie inside the new crown, left out otherwise. `view.ts` measures a view with the product's own `measureBodyView` (and `--without '^arc-'` to confirm the cause).

Also: the decision texts name the carried wood, the joined masses, the moved outlets and count thermal solids of their own apart from outlets (hawthorn 1:100 has three `th-core-*` solids that the old text counted as outlets).

`lib.ts`: files are written in the style they are read in, including which arrays stand on one line (`mesh`: `vertices` and `triangles`; `numeric`: every array of numbers; `none`). The first pass wrote with `JSON.stringify(doc, null, indent)` and so tripled rowan (8.7 → 30.5 MB) and tulip-tree (8.4 → 25.8 MB) in the catalog, with every coordinate on its own line. `restyle.ts rowan tulip-tree` writes them back with one line per mesh array and refuses unless the document is unchanged; it has not run yet either.

New tools: `cure.sh <plant> [validator arguments]` (what the plant needs first, typify with its `crowns.txt` arguments and the validation of the candidate in one capacity request; `validate.sh` takes no request of its own with `INSIDE=1`), `peek.ts` (what a scale holds: solids by kind, thermal solids of their own with boxes, structure by part, shapes by role and regions), `view.ts`, `restyle.ts`. `crowns.txt` names the intermediate files as `TRY/...` instead of absolute paths; hawthorn carries `--wood ^limb-[0-9]+$` (the limbs, not the side branches a scale chose to omit).

### Stone Pine

Not measured in this pass. Reading of `cure-stone-pine.ts`: at 1:100 the joint `joint-pl-e2` is an ellipsoid on the straight chord between the nearest points of `member-pl-e2-axis` and `member-limb-e2` (gap 82 mm, 9 mm half thickness). That it lies 17.5 mm outside the body says the chord leaves the wood between the two, so the branch does not grow out of the limb along that chord (for `w2` and `e2` the gaps are 82 to 94 mm, for `w1` and `e1` about 50 mm). To be checked with `cover.ts` and `lobes.ts` before anything is changed: if the body of the branch begins beside the limb's tip, the wood is to be made continuous (the first ring of the branch on the limb), and the joint then lies in it; a joint must not be thinned or moved to pass the rule.

### Next Steps, in Order

1. `sudo killall fseventsd` on the host (or wait until it has 2.5 GB to give).
2. `./cure.sh hawthorn` (full proof). Expect to read: `joined`, `outlets set`, `wood carried 7` at 1:500, no `STILL HANGING`, then schema 0, validateAsset 0, checkVolumes 0. Land with `cp` of the candidate only then.
3. The other nine with `cure.sh`, one at a time; european-larch 1:500 (12 → 99 solids) still has to be judged against `volumes-monotonic` and the eye.
4. Stone-pine and olive-tree as above; `restyle.ts rowan tulip-tree`.
