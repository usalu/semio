# 🍁️ Finisher p1, part b: autumn sequences of norway-maple, field-maple, sycamore-maple, japanese-maple, sweetgum, tulip-tree

Task: `material` courses of 3 to 6 stops with hand-chosen intermediate materials, so that no stage passes olive brown; sets of the crown at different points of the sequence. Generators changed: `scripts/m02/{norway,field,sycamore,japanese}-maple.ts`, `scripts/sweetgum.ts`, `scripts/tulip-tree.ts`. Shared: kit `look` takes any number of stops, `scripts/f01/joins.ts` compares first and last stop, `scripts/p1/five.sh <asset> <stage> [:flags]` (a stage at 0, 0.25, 0.5, 0.75, 1), `scripts/p1/small.mjs`, `scripts/p1/sub.py`. Every catalog file is the one its generator writes now; every check below ran on that file. `joins.ts`: 0 joins open for all six (it listed nine jumps left from before: tufts and flowers that began a stage at share 0.15 to 0.4, fruit that jumped from green to red at a stage border, the inner single leaves of the Japanese maple jumping from orange to scarlet; all closed).

New materials have swatches in all five styles through the generator's own helper (`swatchesOf` kinds `young`, `yellow`, `orange`; `swatches` hue `fresh`).

| Plant | Check (`proof.sh ABC check`) | Sheets read | Tiles refused for memory |
|---|---|---|---|
| norway-maple | 10:31 rule findings 0, detached 0 | A, B; C (bottom row) of the run at 10:10; five-moment sheet | none |
| field-maple | 10:38 rule findings 0, detached 0 | A; five-moment sheet. B and C drawn, not read | none |
| sycamore-maple | 10:44 rule findings 0, detached 0 | A, C; five-moment sheet. B drawn, not read | dormant axonometric |
| japanese-maple | 10:42 rule findings 0, detached 0 | B; A and C of the run at 10:27 (before the summer course of the outer tiers changed); five-moment sheet | flowering aquarell |
| sweetgum | 10:40 rule findings 0, detached 0 | C; A and B of the run at 10:20 (same 1:50 data); five-moment sheets of autumn-colour, leaf-fall and of 1:500 | none |
| tulip-tree | 10:22 rule findings 0, detached 0 | A, B, C; five-moment sheet (before the shade course got one more green stop) | none |

## norway-maple

- Sets (limbs and flanks by `patchSets`): top 24 %, mid 44 %, low 32 %, shade leaves.
- `autumn-colour`: top `turning #8d9a3c → yellow #d8b53c → gold #d29f34 → amber #d48a30 (new) → orange #c9772f`; mid `late #56733a → lime #b4c043 (new) → yellow → gold`; low `late → late → lime → yellow`; shade `shade #3d6331 → shade → lime → yellow → yellow`. Mid-stage: orange-gold limbs, clear yellow body, yellow-green and green flanks; no olive.
- `leaf-out`: bronze `#9c8050 → pale #b5c267 (new) → fresh #93b653` (was a straight blend through khaki).
- Left: `leaf-out` is still specks at this size; the red of "some branches" is an orange-red, there is no pure red set.

## field-maple

- `autumn-colour`: top `turning #8b9640 → butter #dcc353 → gold #d6ab3b → amber #d9983a (new, "sometimes orange")`; mid `late #4f6936 → lime #b4bf48 (new) → butter → butter`; low `late → late → lime → butter`; shade `shade → shade → lime → butter → butter`. The top set keeps amber through `leaf-fall`.
- `full-leaf`: fruit `green → green → red`, so that `fruit-ripe` begins where it ends.
- Left: as f03 wrote (heavy whips at the flanks of the bare crown, leaf-out as specks).

## sycamore-maple

- Kept modest as the calendar asks. `autumn-colour`: top `turning #7d8440 → dull yellow #b9a04a → ochre #c2a23f → brown #9c8145`; mid `late #4c6235 → lime #a4a94a (new) → dull yellow → dull yellow`; low `late → late → lime → ochre`; shade `shade → shade → lime → dull yellow`.
- `flowering`: tufts `bronze-green #8d7f4b → pale #a2b257 (new) → fresh`. Fruit in `full-leaf` `green → green → red`.
- Left: the three sets differ little by design; at the end of the stage the crown is ochre and brown, which is the species, not a blend fault.

## japanese-maple

- `autumn-colour`: outer single leaves `turning #9da23f → gold #dcab38 (new) → orange #d8792f → scarlet #cf3f2b → scarlet`; outer clusters `turning → gold → orange → scarlet → crimson #a12a30`; inner leaves and clusters `sun → lime #aab947 (new) → gold → orange`; shade `shade → shade → lime → gold → orange`.
- `full-leaf`: outer tiers `fresh → sun → sun → turning` (the straight blend made the whole summer tile yellowish).
- `leaf-fall`: inner single leaves `orange → scarlet` (they began the stage scarlet while ending the one before orange).
- Left: as f03 wrote (bare top a sheaf of upright sprays, twigs at the printable 10 mm).

## sweetgum

- Limb groups as before (purple 1, 4, 7, 10 and the leader; scarlet 2, 5, 8, 11; orange 3, 6, 9, 12; shade inside), the outer lobes of a limb a step ahead of its cluster bodies. `autumn-colour`: purple lobes `sun #42703a → yellow #d0b043 → orange #cf8431 → scarlet #b5432e → purple #8c3046 → purple`, bodies `sun → lime #a7b846 (new) → yellow → orange → scarlet → purple`; scarlet lobes `sun → lime → yellow → orange → scarlet`, bodies one green stop later; orange lobes `sun → lime → yellow → orange → orange`, bodies `sun → sun → lime → yellow → orange`; shade `shade → lime → yellow → yellow` and `shade → shade → lime → yellow`. Mid-stage shows green, yellow-green, yellow and orange side by side, the end yellow, orange, scarlet and wine.
- `leaf-fall`: the yellow inner clusters pass orange on the way to red-brown.
- 1:500 was evergreen on the first sheet C of this pass (10:20: full green crown in dormant, bud-swell and autumn): the one crown shape of the 1:500 drawing (`crown`) and the sun top mass (`m-top-b`) were in no tissue. Bound now (`crown$` as a stroke of the orange bodies, `m-top-` in the purple bodies): bare in winter, green in summer, yellow-green to orange in autumn. I cannot say whether this was already so in f03's sheets.
- Left: at 1:500 the whole crown is one shape and therefore one colour (orange at the end, no purple or scarlet); in `leaf-fall` at 1:500 the leader and some limbs are not drawn while the crown thins (engine, line in `engine-findings.md`); the fruit balls stay dots.

## tulip-tree

- `autumn-colour`: upper `sun #5b8a3c → turning #b0bc48 (made clearer, was #a9b048) → yellow #cdb440 → gold #d2a93a`; lower `sun → sun → turning → yellow`; shade `shade → shade → shade → turning → yellow → gold`; leaf tufts as the upper crown. "Uniform golden yellow, upper crown a little ahead."
- Left: the inner shade mass is drawn hatched and reads as a brownish gold at the end of autumn and in leaf fall (gold to yellow-brown); the five-moment sheet was drawn before the shade course got its third green stop, the proof of 10:22 (sheets A, B, C read) ran on the final file (written 10:10).
