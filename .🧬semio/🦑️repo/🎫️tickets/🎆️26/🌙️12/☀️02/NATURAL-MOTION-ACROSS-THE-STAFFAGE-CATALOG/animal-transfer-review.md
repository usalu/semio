# Animal load transfer

The 48 Hz native replay includes respiration and measures each continuously planted landmark against its own touchdown point. Three.js independently transforms the points. The previous worst excursions were 60.22 mm for the cow, 39.02 mm for the fox and 38.62 mm for the Labrador.

|Clip|Largest planted displacement|Largest absolute landmark height|Deepest realistic 1:50 skin overlap at 24 Hz|
|---|---:|---:|---:|
|Dairy cow, lie-down|3.85 mm, sternum|5.23 mm|6.32 mm, far foreclaw at 8.625 s|
|Red fox, mousing-pounce|2.45 mm|4.07 mm|2.55 mm, near forepaw at 1.583 s|
|Labrador, sit-and-pant|0.96 mm|1.44 mm|2.25 mm, front toe pad at 1.417 s|

The cow alternates its foreleg transfers, supports itself on its carpi, then loads its hocks and sternum. Its near hind sole travels 1.50 mm while planted through 7.15 s. Its subsequent heel-edge contact travels 0.20 mm. Belly and udder compression clear the floor during descent. The measured hind-claw skin overlap is at most 1.70 mm. The fox lands forefeet first, with air under its forepaws during flight. The Labrador settles onto the rump while the forepaws stay planted and the tail sweeps behind it.

The final six-style replay checked 72 style/scale/clip combinations and 624 shared landmark comparisons with zero difference. Exported model matrices agreed with independent Three.js composition to 2.4 × 10⁻¹⁵ in 420 comparisons. Styled drawings have their own visual outlines. At 1:50 and 12 Hz the deepest cow outlines below ground measured 39.8 mm in Aquarell, 65.4 mm in Manga, 15.9 mm in Retro, 60.4 mm in Goofy and 55.9 mm in Futuristic. The fox's deepest styled overlap was 13.3 mm in Aquarell. The seated Labrador's Goofy body overlaps by 45.0 mm and its Futuristic loin by 21.2 mm. These measurements distinguish physical rig support from silhouette overhang.

Reproduce with `animal-transfer-probe.ts`, `animal-transfer-mesh.ts`, `animal-transfer-geometry.ts`, `contact-rendition-replay.ts` and `contact-model-replay.ts`. The point expectations are in `animal-transfer-limits.json`.
