# 🏁️ Finisher r2, 30 December 2026

Tools made on the way, `scripts/r2/`: `frond.ts` (leaf masses with the edge of their species instead of smooth ellipsoids, closed star bodies, same place, bone, id and extents), `leafed.ts` (that for one asset), `crown.ts` (a crown rebuilt as clusters of such masses, limbs added where the frame was bare), `<plant>-asset.ts` (the data of a plant), `live.sh` (validates a draft in `drafts/r2`, puts it live only with 0 issues), `chain.sh`, `go.sh`, `small.sh`, `lib.ts` (bowed frames, twisted pods, furrows, places on the whole skin of a crown). The assets as they were: `drafts/r2/<plant>.before.json.gz`.

| Plant | What was changed |
|---|---|
| small-leaved-lime | Season only: stout stem and arching limbs in place of the straight frame (the grey blobs came from the old bark meshes), masses 8 % fuller and shade masses 30 %, so that the tiers close; hanging bract sprays on the whole skin instead of discs; heart leaves at the nodes in leaf-out; tufts thin along the sprays in leaf-fall; stem sprouts left out. |
| common-ash | Asset: leaf masses with feathered edges. Season: five leaders run on to the top of the crown (no more shoots arching over it), keys as bunches of blades, thinning by tufts. |
| english-oak | One carrying twig more for the tuft that hung free in flowering. |
| sweetgum | Asset: 47 clusters of star-pointed masses, fuller towards the stem. Season: bowed frame ending in a point, red, orange and yellow already at mid-autumn, thinning by tufts. |
| honey-locust | Asset: nine limbs grown out of the leader and upper limbs, 45 clusters of flat feathered sprays in layers. Season: one tree of one bark, bowed limbs, 70 long twisted pods, clear gold, thinning by sprays. |
| red-oak | Asset: masses with sharp, stiff points. Season: one bark colour, scarlet to orange at mid-autumn, no bark lines through the crown. |
| black-locust | Asset: three loose feathered clusters along each limb, small shade masses. Season: crooked stem, leader and limbs of one bark, furrowed bole, 420 hanging white racemes. |
| tulip-tree | Asset: loosely lobed masses. Season: tulip cups drawn 27 by 24 cm, all gold in autumn, thinning by tufts. |
| london-plane-pollarded | Season only: one bark colour and 110 cream, olive and grey plates over bole and head, across the old seam; thinning by tufts. |
| ginkgo | Asset: masses drawn out along the limbs that carry them (leaf sleeves with sky beside). Season: bowed frame ending in a point, the whole crown clear yellow, thinning along the limbs. |

Litter drifts (`scripts/f01/lib.ts`, `drifts`) have a ragged rim now instead of a smooth ellipse; a plant gets them when its generator is run again.

## Final state, 20:40

- All ten: `validate.ts` 0 issues, `proof.sh ABC check` 0 rule findings and 0 detached. Print check of the seven changed base assets (common-ash, sweetgum, honey-locust, red-oak, black-locust, tulip-tree, ginkgo): 0 `realistic` violations at 1:50, 1:100, 1:200 and 1:500 (`scripts/r2/print.ts`, the measure of `why.ts`, one scale a run because `why.ts` as a whole was stopped for memory every time). The style renditions were not measured.
- Sheets A, B and C looked at for every plant, some of them before a last small change (carriers, hidden wood of the renditions, litter rim); those changes were checked by the rules, the elevation again for lime, ash, ginkgo and black-locust.

Still not perfect:

- english-oak: the tile `flowering axonometric` was stopped by the memory guard in both runs, so that one drawing has not been seen since the change.
- Solids at 1:50 are above the 900 of the brief in several stages (small-leaved-lime up to 2300 at the leafing-out stage counted over all looks, common-ash and sweetgum up to 1800); every elevation draws in seconds.
- red-oak: the aquarell rendition still shows its own lower limbs beside the new ones. sweetgum and ginkgo: in aquarell the new upper frame is paler than the trunk of the rendition.
- london-plane-pollarded: rods show through the foliage in autumn, most at 1:200 and 1:500; a short piece of the seam line is left between the plates; no plates on the arms.
- tulip-tree: the summer crown is still a stack of separate bunches at the limb ends.
- black-locust: in full leaf without flowers it is the least certain of the ten to name; stem, racemes and autumn carry it.
- sweetgum and tulip-tree: fallen leaves lie in faint rings in plan (older generator, untouched).
- No second blind test was made: "a stranger names it" is my own judgement.
