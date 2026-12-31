# 🏁️ Finisher r5 (Opus 5.6), 30 December 2026

Successor of r3 for the blossom and fruit trees, the fig and the shrub rose. Everything small runs through `scripts/r3/calm.sh`, every drawing through `proof.sh`.

## How it is done now (`scripts/r5/`)

| File | What |
|---|---|
| `lib.ts` | `clusters`: one tapering slab a place whose rim is made of uneven lobes, round (flower heads) or pointed (leaves), turned so that no view sees it from the edge; `sprays`: one ellipsoid stepped on a spiral round a shoot (berries, buds, haws); `bigLeaves`: single large blades; `spread`: even places instead of random ones; `skin`: places on the crown, thinner at the back where no view looks; `lighted`: which places see the sun and which lie in shade; `peaks`: the most solids a stage shows at one moment |
| `asset.sh`, `look.sh`, `queue.sh` | candidate asset (live only with 0 issues); season and proof of one plant; several in a row |
| `rose-rig.ts`, `rose-styles.ts`, `pens.ts` | joints of the rose where its canes bend; its five renditions; pens under 0.1 mm raised |

A slab costs 0.7 to 1.1 kB, the old tuft 2 to 3 kB. `census` of the kit adds every part a stage ever shows; `peaks` counts what is there at one moment, that is the figure below.

`scripts/r3/crown-asset.ts`: leaf masses of all crowns rounder (no spikes, no long points), twig lines over the crown gone, fig at 1:500 with wood and leaves as outlines of their own. `scripts/render/proof.ts` has one more sheet letter, `S`: first and flowering stage in all five styles; A, B, C are as before.

## Plants

| Plant | What changed | Season file | Most solids at 1:50 (before) |
|---|---|---|---|
| hawthorn | flower: 960 ragged groups of domed corymbs, crown nearly white, green shining through, outline broken; leaf: small lobed groups in two light greens towards the sun, dark ones below; 350 bunches of haws; autumn colour carried by leaf groups, no more flat polygons; last leaves and haws on the twigs | 4.0 MB (5.3) | 1169 (1696) |
| crab-apple | flower: 800 groups, white with pink buds; bunches of six small yellow and red fruits (the plant's own large ones are left out in every stage); green fruit larger and lighter than the leaves | 4.0 MB (5.0) | 1366 (1882) |
| apple-tree | flower: pinkish white in 620 groups with young green leaves between them; 440 single apples of 8 cm (drawn 9), about 110 seen from one side, red above, yellow under the rim, windfalls | 3.3 MB (4.2) | 1321 (1759) |
| rowan | corymbs, berry bunches and feathery leaf groups in the same way | 3.6 MB (4.3) | 1095 (1680) |
| japanese-cherry | groups of pompons, light above and deep pink below; leaf groups; the green coat under the falling petals in a coarser mesh | 3.9 MB (4.7) | 1079 (1978) |
| fig-tree | 580 single leaves with five round lobes in three greens on the face and over the outline, clusters without spikes, 1:500 wood grey again | 1.8 MB (1.7) | 1358 (1789) |
| shrub-rose | rig joints moved to the bends of the canes (they lay up to 20 cm beside them); five renditions redrawn from the plant's own canes, tufts and blooms; pens at least 0.1 mm; canes at 1:200 and 1:500 filled, behind the leaves, no black lines | 1.2 MB | 1021 |

Before means: `census` of r3, which adds up a whole stage; the figures now are the largest number at one moment.

Wind of the rose: no sheet draws a pose, so it was calculated, not seen. In all four poses (calm, breeze, storm, rain) the stretches of a cane part by at most 0.3 mm at a joint (`rose-rig.ts` prints it; before it could be about 8 cm in the storm).

## Proof, final

Asset and renditions 0 issues for all seven (`validate.ts`), 0 rule findings and 0 detached for all seven (`proof.sh ABC check`), `why.ts`: no `realistic` violation, no pen under 0.1 mm in any rendition; what it still lists are covered slivers in the styles (0.13 to 0.19 mm where 0.2 is asked). Season files 1.2 to 3.98 MB. Sheets A, B and C read for each plant, S for the shrub rose.

The memory warden stopped two tiles of crab-apple in the last run (flowering and fruit-ripe at 1:200, pink on sheet C). Only the counts at 1:100 changed in that run; the same 1:200 bodies were drawn and read in the run before.

## What is still not perfect

- The styles of the six trees keep their old, fewer and rounder crowns (only the rose was redrawn): in aquarell the white blossom of rowan and hawthorn partly stands beside the green, in manga the groups lie on large flat discs.
- Axonometric: the groups are slabs of 8 to 14 cm, their cut edges show as a fine comb at the outline.
- 1:500: crowns in leaf are one flat outline with some straight edges; fig-tree likewise. No leaf groups at that scale (below the feature).
- crab-apple at 1:50 in autumn still shows a few round, straight-edged clumps between two near greens; fig-tree keeps some plain edges low on the crown.
- Drought: the crown shrinks and a few apples and crab apples stand free at the rim.
- shrub-rose in retro: the thin side shoots are not drawn (engine, in `engine-findings.md`), so hips stand as dots beside the bare canes. At 1:500 its canes, raised to the printed minimum, merge into one stool in winter.
- hawthorn has one mass with a flat top and a corner at the upper right that the leaf groups cover only in part.
