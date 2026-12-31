# 🏁️ Finisher p2: colour courses and open points

Plants: japanese-cherry, apple-tree, crab-apple, hawthorn, rowan, saucer-magnolia (done by p2 itself), black-locust, honey-locust, wisteria-pergola, grapevine-row, hornbeam-hedge, hosta-clump, privet-hedge (fork A), common-lilac, hydrangea, shrub-rose, fig-tree, european-larch, dawn-redwood, english-yew (fork B). All 20 files were written by their generators and end at `rule findings: 0`, `detached at 1:50: 0`, no tile refused in the last run.

Tools: `scripts/p2/five.sh <asset> <stage>…` (a stage at 0, 0.25, 0.5, 0.75, 1 through f10's `progress.sh`; sheets `🗑️generated/f10/p2-<asset>-<stage>.png`), `scripts/p2/sub.py` (exact replacements in a generator), `scripts/p2/chain-a.sh`. Proof logs and the generators as they were before (`*.before.ts`, for the plants where one was kept) lie in `🗑️generated/p2/` until the ticket is cleaned.

## What holds for all

- A material course is 3 to 7 stops per tissue; the tissues of a crown run the same sequence one or two stops apart, so the crown is never one colour; first and last stop are the end and begin of the neighbouring stages (where a begin changed, the neighbour was changed with it).
- Every new material has a `tint` and a swatch in all five styles (through `swatchesFor` / `swatchTable` / the hue table of the generator; the cherry in its five explicit maps). No check listed a missing swatch.
- **The size-off-1 workaround of f02 could be taken back only where a crown changes as one.** Seen on apple-tree autumn with all sizes at exactly 1: the engine paints an authored outline with what most of its masses wear, not per solid, so at 0.25 the whole crown stayed dark green and at 0.5 it was two flat zones. Taken back: apple-tree `fruit-ripe`, saucer-magnolia `fruit-ripe` (uniform dulling, size now 1, the dulling shows), and hawthorn got its dulling in `fruit-ripe` back at size 1. Kept: every autumn stage of the six, because there the groups differ; apple and magnolia now begin autumn at exactly 1 and leave it within the first eighth (`FADE`). One line for the engine is below.

## japanese-cherry

- Autumn (new `cherry-leaf-amber` #dc9a36, `cherry-leaf-scarlet` #c8472e): outside and top green #4d7a3a, lime #a3a843, yellow #d6b344, amber, orange #c9782f, scarlet; next group one stop behind, ending orange; low and inside green for half the stage, lime, yellow; shade dark green, green, lime. Leaf sprays green, lime, yellow, orange.
- Leaf fall: scarlet → copper #a9522d; orange, scarlet, copper; yellow, amber, orange.
- Check (10:58): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-colour and leaf-fall at the five moments, sheet A. B and C of this run not opened (they hold no autumn tile).
- Not perfect: the scarlet is strong for 'Kanzan' (it is more orange-bronze); the shade mass stays a lime patch into mid leaf fall; the points f02 listed stand (long shoots over the vase, stub `up-3`). The swollen sizes 1.03 / 1.05 are kept: they are the blossom and the foliage coat, not the workaround.

## apple-tree

- Autumn (new `apple-leaf-lime` #9fac4a, `apple-leaf-yellow` #c8b450): early late-green #4f6b3a, lime, yellow, dull yellow #b39a4a; mid two stops green, lime, yellow, blotched #a98a45; low lobes green for three quarters, then lime ("a few stay green"); shade green, lime, yellow, dull yellow. Leaf fall of the low lobes: lime, yellow, dull yellow.
- `fruit-ripe` at size 1 (see above).
- Check (10:59): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-colour (three rounds) and fruit-ripe at the five moments, sheets A and B reduced to half size. C not opened.
- Not perfect: the end of autumn sets clear lime lobes beside tan ones, a hard contrast; `apple-leaf-turning` is no longer used by a stage but still a material of the file.

## crab-apple

- Autumn (new `crab-leaf-yellow` #d4c460): early green, yellow-green #93a04a, clear yellow, pale yellow #c6b257; mid green, green, yellow-green, yellow, pale yellow; low green for three quarters, yellow-green; shade dark, green, yellow-green, yellow. The brown comes in leaf fall (pale yellow, blotched #b39a4c, brown #977a45), the first round had it at the end of autumn and the crown was tan.
- Check (11:00): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-colour at the five moments (two rounds), sheets A and B at half size. Leaf-fall at the five moments rendered, not opened. C not opened.
- Not perfect: autumn still swells to 1.015 (kept workaround); two or three horizontal shoots over the dome as f02 said.

## hawthorn

- `fruit-ripe`: the foliage dulls (new `hawthorn-leaf-late` #4e6b3b), at size 1.
- Autumn (new `hawthorn-leaf-lime` #a2ac48): early dull green, lime, yellow #cdb14a, orange #c98a3a, russet #9a5a34; mid one stop behind, ending orange; low two stops behind, ending yellow. Leaf fall of the low lobes yellow, orange, brown.
- Check (10:59): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-colour, leaf-fall at the five moments, fruit-ripe at 0, 0.5, 1; sheets A and B at half size. C not opened.
- Not perfect: the dulling is slight (#3f6a31 to #4e6b3b); leaf fall from 0.25 on is one orange-brown; one or two lobes hang alone at the very end of leaf fall.

## rowan

- Autumn (new `rowan-leaf-lime` #a8b24a, `rowan-leaf-scarlet` #cb5630, `rowan-leaf-crimson` #8c3a30): early green, yellow #d6b548, orange #d38a36, scarlet, deep red #a8402e; mid green, green, lime, yellow, orange; low green for half the stage, lime, yellow. Leaf fall: red, crimson, brown; orange, scarlet, red; yellow → orange.
- Check (10:59): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-colour and leaf-fall at the five moments, sheets A and B at half size. C not opened.
- Not perfect: one orange lobe hangs alone at the end of leaf fall; `fruit-ripe drought` turns the whole crown tan (as before); autumn swells to 1.015 (kept workaround).

## saucer-magnolia

- Bare crown smoothed: `spurs` of `scripts/m08/lib.ts` takes `sweep` (a shoot leaves along its host and turns then, one cubic arc instead of a quadratic arc that left the host at a right angle; default unchanged for lilac, hydrangea, rose), handed through by `reaching` of `scripts/f02/lib.ts`; the magnolia uses 0.4 for the shoots to the goblets and into the lobes, and grows with more inertia (0.88, turn 13°).
- Autumn (new `magnolia-leaf-lime` #a4ae56): early dull green #5c7440, lime, pale yellow #c9b961, ochre #b89a55, tan #a37f4d; mid one stop behind, ending ochre; low two behind, ending yellow; shade dark, dull, lime, yellow; tufts dull, lime, yellow. Leaf fall yellow, ochre, tan. `fruit-ripe` at size 1.
- Check (11:00): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: dormant enlarged (two rounds), dormant front and plan, autumn-colour and leaf-fall at the five moments, sheets A, B, C.
- Not perfect: the limbs sweep now, but the thin outline-drawn end shoots at the top still show small hooks and steps (the `ends` forks and the upturned tips), and the two leaders still close into an arch over an empty heart. The other points of f02 stand (buds do not read, frost reaches only the asset's 72 goblets, shoots with tufts stand out of the summer masses).

## black-locust

- Blossom on the face: new part `face-racemes`, racemes on the skin of the sun leaf masses wherever no other sun mass covers it (`skinSites`), leaning out and down: 190 at 1:50 (drawn 26 cm instead of 20 so that they print, said in `decisions`), up to 110 masses at 1:100, 50 at 1:200. They come from 3/8 of flowering, once the lobes are full size, and go in the first quarter of full-leaf. Rim racemes 90 (were 150) for the solid budget.
- Autumn (new `locust-leaf-turning` #7d9150, `locust-leaf-lime` #b3b352): outer lobes a: late #62794d, yellow-green #98a352, lime, dull yellow #c6b452, pale #d3c672; b one step behind; c green for half the stage, turning, yellow-green; main lobes one stop behind their outer lobes; shade late, late, turning, yellow-green, dull yellow; tufts late, yellow-green, lime, dull yellow. Leaf fall: b dull yellow → pale, c yellow-green, lime, dull yellow. Pods in fruit-ripe: green #a3b26a, `locust-pod-yellow` #b9ac5e, `locust-pod-russet` #a66c42, red-brown #7a4c37.
- Check (10:44): `rule findings: 0`, `detached at 1:50: 0`. Census 1:50 by largest shares: flowering 1182, leaf-fall 1097, others 634 to 942. File 1417 kB.
- Looked at: autumn-colour, flowering, leaf-fall at the five moments; flowering@0.6 in elevation and axonometric enlarged; sheets A, B, C of the 10:23 run. Not opened: the fruit-ripe tiles and the sheets of the 10:44 run (it differs by a frost entry added and taken out again).
- Not perfect: the face racemes are white marks on pale green clusters, all over the crown, but no white cloud; flowering lies about 280 over the 900 solids by largest shares (one run under load refused its axonometric, the last drew it); shade masses end autumn as dark olive balls; frost leaves the part racemes white (the twin has `WeatherBody.dressed`, the normative JSON schema rejects it: line in `engine-findings.md`); pods still at the rims only.

## honey-locust

- Autumn (new `honey-locust-leaf-lime` #b6c44c, `-leaf-lemon` #d7cf4c, `-leaf-green-gold` #8ea24a): sun lobes green, lime, lemon, pale gold #e3c95c; sun cores green, green, lime, lemon, gold #dcbb3e; shade cores shade, shade, green-gold, lime, gold, deep gold #cfa838; shade lobes shade, green-gold, lime, lemon, gold; tufts green, lime, lemon, gold. Pods green, `-pod-tan` #a59248, `-pod-russet` #8a5534, dark red-brown.
- Check (10:21): `rule findings: 0`, `detached at 1:50: 0`. File 908 kB.
- Looked at: autumn-colour at the five moments; sheets A, B, C of the final run.
- Not perfect: leader leaf green at 1:500 in dormant and bud-swell (engine line of f04/f08); in the bud-swell aquarell tile two twig groups float above the crown; leaf fall keeps one gold per tissue.

## wisteria-pergola

- Autumn (new `wisteria-leaf-turning` #7b9a48, `-leaf-lime` #aebd52, `-leaf-lemon` #cfcb5c): mats dark, dark, turning, lime, lemon, yellow #dbc968; crests one step ahead, ending butter #e6da94; tufts dark, lime, lemon, butter (in leaf fall they now begin at butter, which closed a seam).
- Check (10:08): `rule findings: 0`, `detached at 1:50: 0`. File 636 kB.
- Looked at: autumn-colour at the five moments; sheets A, B, C.
- Not perfect: the crests are small, so mid autumn is one lime canopy with yellower spots, not strongly different zones.

## grapevine-row

- The leaf wall in three tissues by whole ids, no new solids: `canopy-low`, `canopy`, `canopy-top`.
- Courses (new `vine-leaf-lime` #93a640, `-lemon` #c2bc48, `-ochre` #bd9443, `-orange` #c47e38): low lime, lemon, yellow, yellow, ochre; middle green, lime, lemon, yellow; top green, green, lime, lemon, yellow; turning patches yellow, orange, red, red; red patches yellow, yellow, orange, red; leaf fall low ochre → brown first, middle yellow, ochre, brown, top yellow, yellow, ochre, brown. Bunches in fruit-ripe green, green, `grape-veraison` #99697c, `grape-purple` #5e4373, blue-black.
- Check (10:29): `rule findings: 0`, `detached at 1:50: 0` (the first run had one patch detached at 1/8 of leaf fall; the low masses now hold until the patches are gone). File 2937 kB of 3072.
- Looked at: autumn-colour, leaf-fall, fruit-ripe at the five moments, an enlarged strip of the bunches; sheets A, B, C.
- Not perfect: the zones barely show at 1:50, the wall is drawn from merged outlines that wear what most of their masses wear; the patches carry the variety. Mid leaf fall still has large brown lobes.

## hornbeam-hedge

- Autumn (new `hornbeam-leaf-lime` #9fb046, `-leaf-gold` #cfa646, `-leaf-tan` #c8964e, `hornbeam-mass-lime` #84993c, `-mass-yellow` #ac963a, `-mass-tan` #a0763a): face sprays green, lime, yellow #c4a444, yellow, tan, copper #c08a52; wall behind green, green, lime, deep yellow, tan, copper #8a5c36; dry face leaves yellow, yellow, yellow, gold, tan, copper.
- Check (10:46): `rule findings: 0`, `detached at 1:50: 0`. File 655 kB.
- Looked at: autumn-colour at the five moments; sheets A, B, C.
- Not perfect: leaf-out still blends the grey-brown wall into green through a grey olive (left: a brown wall greening); the asset's feather outlines do not change.

## hosta-clump

- Autumn-yellow (new `hosta-lime` #aab563, `hosta-butter` #d2cc6e, `hosta-gold` #cfab4b): outer blades browned #8a8459, lime, yellow #dcc45c, gold, ochre #bc923f; inner blades tired, tired, lime, butter, yellow; petioles petiole, lime, butter, yellow. Shoots: purple, purple, `hosta-shoot-slate` #6f7f9a, blue-green (was mid grey).
- Check (10:47): `rule findings: 0`, `detached at 1:50: 0`. File 375 kB.
- Looked at: autumn-yellow and shoots at the five moments; sheets A, B, C.
- Not perfect: the inner blades end autumn yellow while the remains of dormant begin ochre; the pose jumps f11 listed stand.

## privet-hedge (the two jumps)

- Leafing-out → full-leaf: the eight blocks come in the second half of leafing-out as a dense core inside the leafy twigwork (size 0.66 → 0.88, young green) and reach full size in the first quarter of full-leaf; twigwork and young leaves stay until then.
- Leaf-thinning → winter-thin: flecks peak at mid-stage and are gone by 6/8; from 6/8 the blocks shrink to 0.8 while twigwork, brushes and winter leaves come in; winter-thin begins with the shrunken blocks, which go in its first quarter. Berries on the wall top go by 6/8, the shrivelled ones on the twigs take over.
- Check (10:49): `rule findings: 0`, `detached at 1:50: 0` (the run before had berries detached at 6/8 and 7/8). File 2006 kB.
- Looked at: the four stages at the five moments (before the last berry fix; after it only the mid-stage proof tile); sheets A, B, C.
- Not perfect: softer, not gone. At 0.75 of leafing-out and at the end of leaf-thinning the shrunken blocks stand as eight boxes with slits between the plants and lifted feet; they still appear at 0.66 in one step at about 5/8 of leafing-out; in winter-thin half the blocks drop by hash at 1/8. Stage notes not reworded.

## european-larch

- New `larch-needles-lime` #b4bb4c. Autumn-gold: sun storeys turning #9a9a52, turning, lime, lemon #cdbb48, gold #d6ae3c; shade storeys late #7f9159, lime, lemon, gold, ochre #c2913a; sun sprays turning, lime, lemon, gold, gold; shade sprays late, lime, gold, ochre, ochre; tufts late, lime, lemon, lemon; garlands turning, lemon, gold, ochre. Needle fall: gold, gold, ochre, rust #a9763a; shade ochre, ochre, rust, rust; tufts lemon, gold, ochre, rust.
- Check (10:14): `rule findings: 0`, `detached at 1:50: 0`; the full-needle axonometric f06 never got was drawn.
- Looked at: autumn-gold and needle-fall at the five moments; sheets A, B, C.
- Not perfect: B and C hold no autumn tile, the styles in autumn were not seen; f06's points stand.

## dawn-redwood

- New `metasequoia-foliage-apricot` #d9b06a. Autumn: sun masses late #9aaa50, apricot, pink #dd9c7c, salmon #d08a60, copper #c46a3a; shade masses late-shade, late, apricot, pink, salmon; sprays late, apricot, salmon, copper, copper; feathers fresh, apricot, pink, pink. Leaf fall: copper → rust #8f5233; salmon, copper, rust; pink, salmon, copper, rust.
- Check (10:18): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-colour and leaf-fall at the five moments; sheets A, B, C.
- Not perfect: the shade tissue is exactly the lower three tiers, so mid autumn is two bands (salmon above, apricot below) with a hard line; leaf fall reads copper nearly to its end; manga autumn is all light tone.

## common-lilac

- New `lilac-leaf-lime` #879a4e, `lilac-leaf-yellowish` #b6b662. Leaf fall (the only far change; front-loaded, the lobes are gone after a third): top leaves mildew #6d7f5f, lime, yellowish, autumn #9da455; mid leaves tired #4f6b3d, tired, lime, yellowish, curled #8f8548; tufts mildew, lime, yellowish, autumn, curled.
- Check (10:19): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: leaf-fall at the five moments; sheets A, B, C.
- Not perfect: from 0 to 0.25 the shrub goes quickly from grey-green to yellow-green while most lobes drop; shade lobes stay green until they go; f08's drawing-order points stand.

## hydrangea

- New `hydrangea-head-greenish` #a9b89c: fading heads sepal #8fa3d2, greenish, antique #9f8f84 (was grey at mid-stage). Autumn: crest sun #3f7038, lime #a3ac58, yellow #c4b660, yellow, purple #b48a5c; shoulders sun, fresh, lime, yellow; sunny skirt sun, lime, yellow, purple, wine #9c6a58; lower skirt sun, sun, fresh, lime; pairs sun, lime, yellow; shade leaves now turn too (shade, shade, fresh, lime).
- Outside the colours: `lobe-c9-low` was reported detached in full-leaf at 2/8 (not a stage touched here; f08's check had been clean); `low-leaves` now grows from 0.72 instead of 0.4.
- Check (10:36): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: fading, autumn-colour (twice), leaf-fall at the five moments; sheets A, B, C of the 10:27 run; the sheets of the final run not opened.
- Not perfect: `hydrangea-leaf-purple` is a tan brown, not a reddish purple (f08's colour kept); the hatched core lies over the front lobes (drawing order); at the seam fading → autumn the heads jump from the authored cloud shapes to plain circles (as before).

## shrub-rose

- New `rose-leaf-lime` #8a9c48, `rose-leaf-yellow` #c9b24e, `rose-leaf-russet` #b08c4a, `rose-shoot-turning` #a69650. Autumn-hips: leaves leaf #3f6a36, lime, yellow, autumn #b09a4c; inner leaves leaf, leaf, lime, russet, red #a07a4e; sprouts leaf, lime, autumn. Leaf-out clusters shoot #8c4f3d, shoot, turning, fresh #5f8f43; budding sprouts shoot, turning, fresh.
- Check (10:20): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: autumn-hips and leaf-out at the five moments (leaf-out before the turning colour was lightened); sheets A, B, C after it.
- Not perfect: leaf-out at 0.75 not seen again with the lighter colour; the reddish zone is a russet brown; canes black at 1:200 and 1:500 (asset).

## fig-tree

- New `fig-tree-leaf-lime` #8ea048, `fig-tree-leaf-pale` #bdb85a. Autumn: sun leaves and hearts sun #4e6f38, lime, pale, autumn #cdb659, autumn; shade leaves and hearts shade, shade, sun, lime, dull #98a355; tufts sun, lime, pale, autumn. Leaf fall unchanged.
- Check (10:22): `rule findings: 0`, `detached at 1:50: 0`; the full-leaf axonometric f08 never got was drawn.
- Looked at: autumn-colour and leaf-fall at the five moments; sheets A, B, C.
- Not perfect: only two zones (the hearts must wear their leaves' colour), the sun crown turns as one; limbs leaf green at 1:500 in dormant and bud-swell (engine finding).

## english-yew (arils)

- "holly-red details" is read as the red details of the yew: the catalog has no holly. The part `arils` no longer draws single arils: the end of a fruiting spray with its three to five arils is one red body of 7.5 by 6.5 cm, half sunk in the needle mass, six scattered a group on faces and lower rims: 200 groups at 1:50, 110 of 11 by 10 cm at 1:100, 50 groups of 20 by 17.5 cm at 1:200 (none before), none at 1:500. `decisions` say so in en and de with the reason. Red #cc3226.
- Arils-ripe: seed #6e8e49, `yew-aril-turning` #b9a63e, `yew-aril-orange` #d2672c, aril (red from the middle on; the blend was brown). `scripts/m10/conifer.ts` untouched.
- Check (10:45): `rule findings: 0`, `detached at 1:50: 0`; the two runs before each refused one tile for memory under load.
- Looked at: arils-ripe at the five moments; sheets A and B of the 10:39 run, C of the 10:27 run; the sheets of the last run not opened (it differs in the winter-rest share of the arils).
- Not perfect: the arils read as red dots in groups in elevation, plan and at 1:200, but they are spray-sized marks, not arils; grey specks in manga; 792 to 860 solids a stage.

## Left open

- Engine: an authored crown outline whose masses wear different materials at size 1 is painted in the majority colour, not per solid (apple-tree autumn at size 1; grapevine wall), so the size-off-1 workaround stays in every autumn stage of the f02 plants. Line added to `engine-findings.md`.
- Engine/schema: `WeatherBody.dressed` is in the typed twin, the JSON schema rejects it (black-locust frost).
- Sheets not opened after the last run are named per plant; the autumn stage is on no B or C sheet of any plant, so styles and coarse scales in autumn were seen for none.
- One or two last lobes hang alone at the end of leaf fall (hawthorn, rowan, magnolia): share courses of f02 that end above 0, not touched.
