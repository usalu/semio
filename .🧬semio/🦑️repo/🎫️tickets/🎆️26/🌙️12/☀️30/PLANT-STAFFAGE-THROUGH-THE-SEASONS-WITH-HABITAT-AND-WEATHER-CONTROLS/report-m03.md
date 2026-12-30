# 🌰️ Report m03: horse-chestnut, small-leaved-lime, hornbeam-hedge

Status: all three season files are written to the catalog (`node scripts/m03/<asset>.ts`), NOT yet validated by the full check and NOT yet seen on real sheets: my checks and sheets sat in the render queue until it was reset for a central pass. What I looked at are my own sketches (below).

## Shared (scripts/m03)

- `lib.ts` `readTubes`: both trees draw their wood as polyhedron tubes; the kit reads a polyhedron as the long axis of its box (limb radius 1.1 m, straight). `readTubes` reads ring centres (horse chestnut) or slices across the principal axis (lime). Defect of the kit, `scripts/kit/🟦️.ts` `woodOf`, reported as blocker g1-m03-581.
- `sketch.ts` (wood as strokes, 1 s), `shade.ts` (shaded triangles through `seasonedAsset`, only under `repo capacity run`), `sheet.sh` / `check.sh` (clients of `render.sh`).
- Static rule "touch neither the plant nor an attached part" tests a part alone against the asset (check line 176): reported, `--attach` counts.

## horse-chestnut

- Wood: the kit's space colonisation gave loops under the lowest limbs and strands along the crown surface in plan (three parameter rounds, sketches `hc-*.png`). Replaced by `swept()`: one branch for every straight shoot of the asset (217), from its foot through the centre of its leaf mass on to the mass surface, turned outwards and up, tapered to an 18 mm end; `ends` adds an opposite pair near every second end. The asset's sticks (`tw-`) and candles are hidden by tissues; candles are a part on the grown ends (`spindles`, one body of revolution each, six tiers at 1:50).
- Parts: twigs, buds (30 mm end buds, 13 mm side pairs), young-leaves (hanging seven-fingered hands), candles, husks, conkers (ground), litter, snow.
- Leaf masses are three tissues by id (`lobe-0/1/2`) plus shade leaves, so browning runs from one third of the crown to the next (leaf miner, then yellow and rust).
- Poses: the default pose `candle-bloom` is titled "Calm"; `summer-calm`, `conker-fruit`, `wet-snow` left out. `summary` without "in May".
- Sources: https://en.wikipedia.org/wiki/Aesculus_hippocastanum (buds, panicles 10–30 cm, fruit), https://www.woodlandtrust.org.uk/trees-woods-and-wildlife/british-trees/a-z-of-british-trees/horse-chestnut/ (stout twigs, sticky buds, leaf scars), https://en.wikipedia.org/wiki/Horse-chestnut_leaf_miner (browning from midsummer). Both Wikipedia and Woodland Trust pages were fetched in this session; the autumn colours and the 2–3 cm bud length come from the habitat calendar, not from these pages.

## small-leaved-lime

- Wood: the asset has a real skeleton, but its last order is straight combs (`*-b*-t*`, 150) and blunt limb ends. Combs hidden by a tissue; `sprays()` puts one arching twig into every leaf mass (242) from the nearest wood, outwards, the end hanging over, plus two-rowed side twigs (`ends`, distichous).
- Parts: twigs, buds (1:50 only), young-leaves (folded hearts), bracts (pale, drying tan, hanging into winter), flowers (cream clusters under the bracts, turning to nutlets), litter, snow.
- Leaf masses are three tissues by tier (1–2, 3, 4–5 and top), shade leaves and sprout leaves: yellow and fall start at the top.
- Sources: https://en.wikipedia.org/wiki/Tilia_cordata, https://www.woodlandtrust.org.uk/trees-woods-and-wildlife/british-trees/a-z-of-british-trees/small-leaved-lime/ (fetched). Sources disagree on the buds: Woodland Trust "shorter than 4 mm", habitat calendar 5 mm swelling to 8 mm; I took the flora page for the resting bud (not drawn, below the feature) and the calendar for the swollen one (drawn at 10 mm in bud-swell and leaf-out only).

## hornbeam-hedge

- Wood: `clipped()` constructs the twigwork: both stems of each plant run on as leaders to the top, 24 face, 6 top and 8 end twigs a plant end exactly in the clipped faces (battered box 0.69 → 0.56 m), half forked.
- Tissues: `mass` (six blocks, `hedge-core`), `sprays` (the 540 face leaves of the asset): the sprays are the retained dry leaves (copper → pale, share 1 → 0.45 over winter). The blocks keep their size: the one full check that came back (74 failures) showed that shrinking a block detaches the sprays on it; instead the twigs end 2 cm proud of the faces. That fix is not re-checked.
- Parts: twigs, young-leaves (pleated, 1:50), flush (yellow-green and reddish tufts on the top, the authored stage), litter (three patches along the row, most in leaf-out when the old leaves are pushed off), snow (flat slab a block; the kit's ellipsoid cap came through the faces).
- No buds part: at most 10 mm long and 2–3 mm thick is below the printable 10 mm at 1:50. No catkins: a hedge clipped twice a year hardly flowers and the calendar has no such stage.
- Sources: https://en.wikipedia.org/wiki/Carpinus_betulus, https://en.wikipedia.org/wiki/Marcescence, (both fetched; Wikipedia: buds at most 10 mm, pressed to the twig, leaves 4–9 cm, corrugated; Marcescence: hornbeam keeps dead leaves until wind or spring growth removes them). The RHS page named in the script docstring was not fetched: unverified.

## Proof

- Third-party check of the wood reading: `node scripts/m03/vectors.ts x.json && ~/Library/Caches/semio/staffage-oracles/geometry/bin/python scripts/m03/check.py x.json`: 10 of 10 axes agree with numpy (direction within 0.4 degrees of the SVD axis, length within 8 cm, radius within 35 % of the mean vertex distance from the axis).
- Static check, earlier drafts: horse-chestnut 15 failures, all the per-part "touch neither" rule; lime the same rule plus one bud of 9.9 mm (widened since). Hedge full check: 74 failures, all detached sprays or flush from scaling (changed since, see above). No check has run on the files now in the catalog.
- Census at 1:50 (solids per stage, guide asks for about 700): horse-chestnut 648 to 1134 (leaf-out), 1409 kB; lime 782 to 1312 (full-leaf), 1048 kB; hedge 791 to 1123, 399 kB. The assets alone have 655, 574 and 589.
- Looked at (kept in `🗑️generated/m03/`): wood sketches of both trees at 1:50 in elevation, front and plan, horse chestnut at 1:500, lime at 1:200; shaded sketches through `seasonedAsset` of the hedge (six stages in elevation, three in axonometric, snow) and of the horse chestnut (dormant, leaf-out, flowering, before the last changes). No real preview sheet of any plant; nothing of the lime beyond bare wood; no coarser scale with leaves; no style.

## Open points

1. Over the solid budget in every leafed stage of all three plants; I did not cut further because the bare crowns need the twigs.
2. Horse chestnut: in the shaded sketch leaf-out read as a shrunken summer crown and the candles were buried in the leaf masses. Changed since (leaf masses reach only 70 % by the end of leaf-out, larger hanging leaves on 190 ends, branch ends pushed 7 % beyond the masses, candles 34 cm on 110 ends): not looked at again.
3. Lime: the bare crown is tiered like the asset's skeleton, not the dense dome the calendar describes; the sprays arch and are two-rowed, but an arborist would hesitate. The asset wood ends blunt (30–60 mm) where a 10 mm spray starts: a jump in thickness remains on some limbs.
4. Hedge: a block is opaque, so "twigwork showing through" is only the cut ends and the thinning face leaves.
5. Defect, asset files: horse-chestnut `tw-*` and lime `*-b*-t*` are straight helper sticks and combs; hidden by tissues here, a cleaner asset would not have them.
6. Defect, kit `woodOf` (`scripts/kit/🟦️.ts`): polyhedron wood read as a box axis. Defect, check line 176: parts judged one at a time. Both in blocker g1-m03-581; the stalled queue in g1-m03-591.
7. `shade.ts` is heavy for the trees (1 M triangles in the bare chestnut): the warden stopped it twice when I ran it bare; it now runs only under `repo capacity run` (`shade.sh`), which never got a grant.
8. The instruction to stop submitting and report came from the render queue's own answer ("QUEUE RESET by the coordinator"), not from a message to me.
