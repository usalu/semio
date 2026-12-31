# 🏁️ Finisher r4: the broadleaf crowns, the conifers with pads, the willow

Order: sycamore-maple, field-maple, norway-maple, european-beech, horse-chestnut, black-alder, japanese-maple, saucer-magnolia, atlas-cedar, scots-pine, stone-pine, norway-spruce, european-larch, weeping-willow.

## How it is done

- `scripts/r4/arbor.ts`: stem, limbs and side branches with bends of their own, stated limb by limb for each species; foliage as clouds on those branches, each a core and a handful of ragged tufts; fitted to the declared box per scale. The three views are `body` shapes, so drawing and body are one.
- `scripts/r4/publish.ts`: an asset goes live only with 0 issues (asset and five renditions), else to `drafts/<id>.asset.json`.
- `scripts/r4/crown.ts`: season tissues of such a crown. Cores go first in leaf fall, tufts shrink and thin along the branches; strewn litter without rows or rings.
- `scripts/r4/conifers.ts`: boughs with lit plates over a darker underside (cedar, both pines).
- Colour (coordinator, 30 December, evening): `dealt` in `crown.ts` deals the clouds one by one to five groups (height, distance from the stem, sunny side, nearly half chance; a cloud that shares its group with more than one of its four nearest neighbours moves on), and `walking` leads all groups along one path of colours 0.8 stops apart. No limb or flank turns as a block.
- `scripts/r4/turn.sh <plant> <season generator> <letters> <check|no-check>`: asset, season, validation, proof. `calm.sh` holds every small script until memory pressure is at level 1.
- Originals before the change: `🗑️generated/r4/original/*.gz`.

One slip: the very first run of `scripts/r4/sycamore-maple.ts` (about 18:03) started at pressure level 2, because the level was printed and not checked. It wrote nothing live. Everything since goes through `calm.sh`.

## What changed, plant by plant

| Plant | Before | Now |
|---|---|---|
| sycamore-maple | lollipop of lobes, balloon discs | short massive stem, few heavy limbs, big round clouds with shade between them, flowers in young leaf, brown and yellow clusters |
| field-maple | the same lollipop, smaller | forks low into three crooked stems, dense round crown of small clouds, butter yellow |
| norway-maple | the same lollipop | through stem, steep even limbs, closed egg, yellow-green corymbs on bare wood, gold |
| european-beech | scalloped mass, discs | smooth pale stem on its flare, flat fans laid like shingles, copper fall |
| horse-chestnut | scalloped mass, candles invisible | limbs that sink and turn up, large white candles all over in May, limp seven-fingered hands in leaf-out |
| black-alder | stack of circles | the old wood, ragged layers in a slender cone, golden catkins, dark cones, falls green |
| japanese-maple | stacked hats on ruled shelves | boughs that arch and droop at different heights, slashed sheets, scarlet and crimson |
| saucer-magnolia | mirrored V with joint bands, lollipop blooms, pads | four stems with bends of their own, open goblets with a deep base, loose clouds |
| atlas-cedar | eleven lozenges on spokes | 25 boughs with level plates in many storeys, dark beneath |
| scots-pine | floating lozenges, hard bark line | twelve bent orange limbs with rounded pads, grey plates climbing into the orange bark |
| stone-pine | dark pad across the trunk | ribs of an umbrella rising into one dome |
| norway-spruce | identical triangles in two tones | whorls of single sagging boughs, shorter ones between, shade under each |
| european-larch | litter as discs | strewn needles; asset unchanged |
| weeping-willow | cap over loose strips | curtains close with the cap, leaf fall in strands; asset unchanged |

## After the second blind test (31 December)

The three maples were taken for each other and the chestnut was not known in autumn and bud-swell. `scripts/r4/leaf.ts` now draws the true leaf outline of each, and 140 to 210 single leaves of it hang on the face and the rim of the crown from full leaf to the end of autumn (enlarged, the true size stands in the decision texts).

| Plant | Marks added at 1:50 |
|---|---|
| field-maple | small rounded leaves at the rim, wide pale cork on the twigs, pure butter yellow |
| norway-maple | pointed leaves at the rim, clear yellow to gold, no orange clusters any more |
| sycamore-maple | coarse blunt leaves, flower tassels drawn twice as long, pinkish patches of flaked bark on the stem, dull ochre and brown |
| horse-chestnut | hanging seven-fingered leaves at the rim, fat buds on the upturned shoots, rust-brown autumn, larger husks on the crown and conkers on the ground |

These marks were judged by me only; no third blind test has been made.

## Gates

- `validate.ts`: 0 issues for all 14.
- `proof.sh ABC check`, last run of every plant between 00:20 and 01:46 on 31 December: 0 rule findings, 0 detached, no refused tile. Sheets A, B and C of all 14 were read by me; for larch, cedar, both pines, spruce, beech, alder and willow sheet A and C were read before that last run, sheet B after it.
- Style findings: 0 for 13 plants; stone-pine 5, all the same: in manga at 1:100 the stem ends one sample below the tip.
- Print check: no `realistic` violation at any scale for the 12 redrawn assets (`scripts/r4/realistic.ts`, the measurement of `why.ts` for that style alone); larch and willow assets are unchanged. Pens under 0.1 mm in the renditions of all 14 were raised to 0.1 mm.
- Left in place: the originals (`🗑️generated/r4/original/`) and eight stale drafts of refused attempts (`drafts/*.asset.json` of atlas-cedar, black-alder, horse-chestnut, japanese-maple, norway-spruce, saucer-magnolia, stone-pine, sycamore-maple); both can go once the redraw is accepted.

## Open

- Bud-swell of sycamore, field maple, Norway maple and beech still looks almost like dormant at 1:50.
- The stages of the evergreens differ little in elevation: the cedar's five are told apart by tint and small cones only.
- 1:500: sycamore, field maple, Japanese maple and alder flower without anything that shows; the willow's stem shows through the curtain in full leaf.
- Asset files above 5 MB: beech 6.0, chestnut 5.8, Norway maple 5.6, alder 5.1.
- Stages with twigs and leaves together hold 1500 to 2000 solids at 1:50, above the 900 of the brief; their axonometric tiles need a calm machine.
- The style renditions of these plants were refitted by lane r7 after my redraw; they are described in `finish-r7.md`.
