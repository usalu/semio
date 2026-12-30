# 🏁️ Finisher f01: common-ash, european-beech, english-oak, red-oak, small-leaved-lime, horse-chestnut

## Final state (08:10)

| Plant | Check (`proof.sh … check`, on the file now in the catalog) | Real sheets of the final file | File |
|---|---|---|---|
| common-ash | rule findings 0, detached 0 (08:10) | A, B, C | 1660 kB |
| european-beech | rule findings 0, detached 0 (08:00) | B; A and C of 07:23 (only sprays and frost changed after) | 2374 kB |
| english-oak | rule findings 0, detached 0 (08:09) | A; B and C of 07:45 (only the twig roots and the size of the young masses changed after) | 1378 kB |
| red-oak | rule findings 0, detached 0 (07:53) | A, B, C | 1372 kB |
| small-leaved-lime | rule findings 0, detached 0 (08:09) | A, B; C of 07:48 | 1324 kB |
| horse-chestnut | rule findings 0, detached 0 (08:05) | A, B, C | 1935 kB |

`joins.ts`: 0 joins open for all six. Tiles the proof itself refused for memory ("given up: the process was stopped three times"): `flowering axonometric` of english-oak, small-leaved-lime and horse-chestnut; nothing in the data. Solids at 1:50 beyond the asset's own run at 900 to 1250 in the fullest stage (leaf-out or flowering), above the "about 900" of the brief: the twigs, the carriers and one core a leaf tuft are what keeps the check at 0; the fullest stages draw in 3 to 9 s a tile.

Open, honestly: the lime shows bark-grey blobs in the bare planar views (engine or asset drawing, cause not found, `engine-findings.md`); the lime's bare crown is tiered, not a dense dome; buds and flower tufts of the ash are specks at true size; style renditions with their own simpler limbs (aquarell) show the season twigs beside their limbs.

Generators: `scripts/kit/common-ash.ts`, `scripts/m01/{european-beech,english-oak,red-oak}.ts`, `scripts/m03/{small-leaved-lime,horse-chestnut}.ts`. All six season files in the catalog are written by them (never by hand).

## What I added for all six (`scripts/f01/`)

- `lib.ts`
  - `zoned()`: the crown masses of one material as tissues by exposure (outer and upper first) with chance mixed in, each mass named whole (`lobe-012$`), so that leaves come, colour and fall zone by zone and interlocked instead of in horizontal bands.
  - `pairs()`: an opposite pair of round organs as one solid (ash flower tufts).
  - `drifts()`: low mounds of fallen leaves, role `ground`; flat litter is invisible edge-on, the drifts are the band of leaves the elevations show (confirmed on the real sheets).
  - `hullSites()`: places on the outer surface of the crown masses that no other mass covers, for what must be seen on the crown (chestnut candles, lime bract sprays). Organs there are attached only while their mass is whole, so they are shown only in stages with share 1 and size 1 of the masses.
- `joins.ts <asset…>`: lists every tissue and part whose look at the end of a stage is not the begin of the next (share, size, girth, material; the year is a ring). All six: `0 joins open`.
- `sketch.ts`: a stage sketch without the engine (share by the engine's hash rank, size about the pivot, material blended, painted back to front). The proof queue gave me one sheet in about 40 minutes, so sizes, counts, colours and courses were decided on this sketch and then confirmed on the real sheets; where both exist they agree closely.
- Kit (`scripts/kit/🟦️.ts`): `census` did not understand whole ids (`…$`) of a tissue, fixed. (My fix of the litter rings was overtaken at 06:56 by another worker's rewrite of `litter` into scattered groups; the six scripts use it with their old ring numbers.)

The same pattern in every plant, because the drafts all failed the same way:

1. Leaf-out is carried by a part (young leaves about a soft core at shoot ends or along shoots), not by the crown masses; the masses appear small afterwards and grow to the authored crown within the first third of the following stage. No mass appears at full size anywhere.
2. Autumn colour and leaf fall run through interlocking zones or limb groups; no horizontal band.
3. Leaves on the ground: drifts in leaf fall, fading through the winter.
4. Every stage joins the next (checked by `joins.ts`).

Engine findings written to `engine-findings.md` (not worked around): authored limbs vanish when a part solid lies in front of any bark solid of the parent bone (oaks: shoot ends then hang free); the stem vanishes where leaf masses cover half of it (twig rule applied to the trunk).

Added after the first real checks (06:40):

- Kit, a third real defect fixed (`grow` in `scripts/kit/🟦️.ts`): a grown branch began at the second station of its smoothed curve, 10 to 14 cm beside its parent, and was not carried along when the bent tip moved the parent. The real check of the ash listed 148 detached twigs in every bare stage. A branch is now finished after its parent, carried by what moved the parent at the fork, and its first station is the fork. Every plant grown with `grow` gains from regenerating (m01 keeps grown wood in `🗑️generated/m01/cache`: run once with `--fresh` as the LAST argument after an output path, or delete the cache).
- `lib.ts` `carriers()`: a twig into every crown mass that holds no wood. Without it a leaf mass shown small (leaf growth) or left alone by its fallen neighbours hangs in the air and the check lists it (`lobe-…`).
- `lib.ts` `withStyles()`: the style renditions have their own leaf solids under their own ids; every tissue that names solids by id (mine by zone, m01's by limb, m03's by tier, the chestnut's asset candles) left the rendition's foliage standing in winter. The rendition solids are now dealt to those tissues by exposure (seen: `dormant manga` of the chestnut is bare).
- `hang.ts <asset> [--why] [--masses]`: estimate of what hangs in the air without the engine (point clouds, 2 s a plant). It reproduced the real findings (chestnut: 3 loose masses against 4 real ones at flowering 1/8) and was used to set the smallest size of the masses and the carriers. Polyhedron limbs give it a few false alarms of 4 to 9 cm.
- Memory: the real check of one of these trees needed 2.4 to 2.7 GB and was stopped by the warden for the chestnut sixty times in a row. Two thirds of the mesh load were the flat litter rings (up to 256 copies a ring) and the ash keys; with the new `litter` of the kit and six keys a bunch the checks ran at 420 to 660 MB.
- `lib.ts` `rooted()`: see english-oak.

## common-ash (`scripts/kit/common-ash.ts`)

- Changed: sun and shade clusters in an outer and an inner zone each; flower tufts as 300 opposite pairs of 6 by 5 cm (were 18 mm knots, invisible); end buds drawn 26 by 18 mm on 150 shoots and 80 side pairs; leaf-out carried by 200 tufts (four leaves about a core), the clusters come small in full-leaf (size 0.5 to 1 in the first third); key bunches as a hanging body of 18 by 10 cm with six keys, spread by chance (were all in the upper left); `leaf-colour` dull yellow outside, pale yellow-green inside, the inner shade leaves drop green; leaf fall from the outside in; drifts; 101 carriers; 1:500 has leaf-out masses.
- After the second real check: buds are no longer resized (three of 230 swollen buds were listed detached, the pivot fault f04 describes in `engine-findings.md`), flower tufts grow from 0.5 instead of 0.25, snow lies on the grown branches only (a carrier under snow was below the printable 100 mm at 1:500), and 170 key bunches hang under the outer leaf clusters while these are complete (`hullSites`; on the first real sheet the ripe keys were hidden inside the crown).
- Real sheets seen: A, B, C of 07:56 and 08:10: axonometric, plan and front right, snow as white ridges, drought thins and yellows, `flowering aquarell` bare, manga in its palette; `flowering frost` shows nothing because the stage is leafless (frost acts on leaf tissues only).
- Checks: 05:52 rule findings 0, detached 56 moments (the twigs the kit left beside their parents); 07:56 rule findings 1 (snow), detached 23 moments (three buds, one tuft); 08:10 rule findings 0, detached 0.
- Not perfect: flower tufts and buds are true to size and therefore specks on a 25 m tree; a few twigs loop in the lower crown; frost has no picture in the bare stages.

## european-beech (`scripts/m01/european-beech.ts`)

- Changed: sun clusters in four interlocking shells (rim, outer, middle, inner) instead of four height bands, which drew hard horizontal stripes in `fruit-ripe` and `autumn-colour`; leaf-out as 230 drooping veils of 90 by 45 cm along the long shoots (the limbs show through), the clusters fill out from the inside during `flowering`; colour and fall from the rim inwards; buds as spindles of 34 by 10.5 mm (the true 24 by 3 mm did not print); tassels, cupules and veils sit on the long shoots only, because the sprays are thinned in summer and organs on them would hang free; cupules drawn 40 by 32 mm; plumb shoots of the lowest limbs lean outwards (they stood as posts under the skirt); 74 carriers; drifts; coarser scales get leaf-out masses along the shoots.
- Real sheets seen: A, B, C of 07:23 (leaf-out as a veil, the crown closing in `flowering`, autumn in shells, leaf fall with the band of drifts, snow, drought, coarser scales), B again at 08:00. Frost was nearly black on the first B and is now a brown of the inner and lower crown.
- Checks: 07:23 rule findings 0, detached 3 moments (two sprays whose parent spray a thinning share had dropped: the sprays now stay complete until the leaf clusters are all there); 08:00 rule findings 0, detached 0.
- Not perfect: the asset's own leader carries one leaf cluster like a ball above the crown; `fruit-ripe` is one flat dark green.

## english-oak (`scripts/m01/english-oak.ts`)

- Changed: `flowering` (leafing and catkins) is carried by 170 rosettes about a core of 40 cm and 130 catkin bundles, the clusters come in small in the second half and fill out in `full-leaf`; twigs and end shoots stay in every stage (m01 thinned them in summer, which left acorns and tufts hanging); acorns drawn 36 by 24 mm on 90 stalks; catkins rise and fall inside the stage; drifts.
- The coordinator's finding "shoot ends at the top hang free, the limbs that carry them are missing" was the engine's (two lines in `engine-findings.md`); the sheets of 07:45 draw every limb in every stage, so it is fixed there.
- 23 twigs were listed detached at 07:45: the limbs are meshes read as centre lines, which lie 1 to 3 cm beside the true mesh where a limb bends (measured against the mesh). `rooted()` in `lib.ts` gives every twig that leaves a mesh limb a first station inside the mesh; the young leaf masses come at size 0.4 instead of 0.3 (two were listed loose).
- Real sheets seen: A, B, C of 07:45, A again at 08:09. Checks: 07:45 rule findings 0, detached 32 moments; 08:09 rule findings 0, detached 0.
- Not perfect: the limbs of the asset are straight herringbones, so the crown is less gnarled than an old oak; in the aquarell style the season twigs float beside the rendition's simpler limbs.

## red-oak (`scripts/m01/red-oak.ts`)

- Changed: as the English oak (rosettes of drooping bristle-lobed leaves about a core, clusters small in the second half of `flowering`, twigs kept all year, acorns drawn 36 by 30 mm, drifts); a bronze flush in the middle crown at the end of `fruit-ripe` so that the autumn blend passes through orange instead of mud; 92 carriers (the red oak's leaf masses are large and half of them held no wood).
- Real sheets seen: A (05:31), A, B, C of 07:53: bare crown, leafing in tan and yellow-green, red top over orange and olive, leaf fall; the stem is drawn again under the crown (it vanished on the sheet of 05:31, engine). Check 07:53: rule findings 0, detached 0.
- Not perfect: autumn at mid-stage is still brownish in the low crown (a material blends linearly from green).

## small-leaved-lime (`scripts/m03/small-leaved-lime.ts`)

- Changed: leaf-out carried by 220 small flushes (three folded hearts about a body of 30 cm), the masses fill out in `full-leaf`; twice as many two-rowed side twigs; bract sprays as a pale body with four bracts, flowers as 12 cm clusters; 190 flowering sprays on the face of the crown (`hullSites`) from the appearing of the bracts until the nutlets ripen, which is what makes the crown lighter; dry bracts smaller in winter; drifts; 1:500 has leaf-out masses.
- Real sheets seen: A (05:30), A, B, C of 07:48, A and B of 08:09: all stages read, the flowering crown is speckled pale. Checks 07:51 and 08:09: rule findings 0, detached 0.
- Bark-grey blobs in the bare planar views since 07:48 (one in the elevation, three in the front, one over the stem in plan; none in the axonometric): cause not found, described in `engine-findings.md`; binding the two odd leaf shapes of the asset with `strokes` did not remove them (the `strokes` stay, they are harmless).
- Not perfect: the bare crown is tiered like the asset's skeleton and its leaf pads, not the dense dome of the calendar; I tried 300 more twigs grown into the pads (sketch) and took them out again: the gaps between the tiers are the asset's, in leaf too.

## horse-chestnut (`scripts/m03/horse-chestnut.ts`)

- Changed: sun masses in three interlocking zones (the low and inner one browns first) instead of thirds by id, which drew a hard band; leaf-out carried by 190 hanging umbrellas (five hands about a body of 52 cm); the masses fill out at the begin of `flowering` (the authored stage); candles: 120 on shoot ends (buds from leaf-out on) and up to 260 on the outer surface of the leaf masses, shown once the masses are complete, so that the white stands all over the crown in every view (the first real sheet showed almost none: candles inside the masses are hidden); frost browns the middle and upper crown only; carriers; drifts.
- Real sheets seen: A, B, C (06:11 to 06:36): candles all over the crown in elevation, plan (white dots) and axonometric; snow ridges; drought scorches; `dormant manga` bare; 1:100 to 1:500 read, candles enlarged by design. `fruit-ripe axonometric` and once `dormant axonometric` were refused for memory by the proof, not by the data.
- Checks: 06:37 rule findings 4 (candles on the face that missed the true mesh of their mass at each scale), detached 12 moments (the same candles, and four leaf masses at flowering 1/8); since then the places are cast onto the true mesh (numpy check below) and the masses start at 0.55 with carriers; 08:05 rule findings 0, detached 0.
- Not perfect: the lowest swept branches have angular elbows.

## Third-party check of the helpers

`node scripts/f01/vectors.ts x.json && ~/Library/Caches/semio/staffage-oracles/geometry/bin/python scripts/f01/check.py x.json` (numpy): 60 places of `hullSites` lie 8 cm inside the mesh of their mass along their direction (worst deviation 1e-15 m) and in no other mass; 258 `carriers` start on the wood, end inside their mass and taper; `zoned` gives disjoint zones that cover every mass with the shares asked for. The first run of this check found that the chestnut's asset candles were read as crown masses and got carriers and candles of their own; fixed by `pick`.

