# 🍂️ Finisher p1, part a: common-ash, european-beech, english-oak, red-oak, small-leaved-lime, horse-chestnut

Generators changed: `scripts/kit/common-ash.ts`, `scripts/m01/{european-beech,english-oak,red-oak}.ts`, `scripts/m03/{horse-chestnut,small-leaved-lime}.ts`. Shared: `scripts/kit/🟦️.ts` (`look` takes a material course of any length the schema allows), `scripts/f01/joins.ts` (the end of a stage is the last stop of a course), `scripts/p1/five.sh <asset> <stage>` (a stage at 0, 0.25, 0.5, 0.75, 1 on one sheet, through `scripts/f10/progress.sh`). Every catalog file is the one its generator writes now; `joins.ts`: 0 joins open for all six.

## Task 1: colour courses

Every green-to-colour blend is now a course of hand-chosen stops; each zone of a crown stands at another stop at the same moment (the leading zone runs through the whole sequence, the others start later and stop earlier). New materials have swatches in all five styles through the swatch helper of their generator. Seen on `🗑️generated/f10/p1-<asset>-<stage>.png` (five moments each): no tile passes olive brown.

| Plant | Stage | Sequence (hex) | Zones |
|---|---|---|---|
| common-ash | leaf-colour | late `#5a7340` → new turning `#8ba44a` → pale `#a3aa58` → autumn `#b9b257` | outer sun: all four stops, ahead; inner sun and outer shade: late, late, turning, (turning,) pale; inner shade stays late green and drops green; leaf tufts as outer sun |
| european-beech | autumn-colour | late `#4f6b31` → turning `#a3b041` (was `#93993f`) → golden yellow `#d3ac36` (was `#c9a53c`) → orange `#c27f32` → copper `#a55f2c` | rim: all five; outer: to orange; middle and shade: late, late, turning, yellow; inner: yellow-green only at the end |
| european-beech | leaf-fall | … → copper → new russet `#8e4f29` | rim copper → russet; outer orange → copper → russet; middle and shade yellow → orange → copper; inner turning → yellow → orange → copper |
| english-oak | fruit-ripe, autumn-colour, leaf-fall | late `#4c6332` → yellow-green `#93a040` (was olive `#8e8c3f`) → ochre `#c39b38` (was `#b9923d`) → new amber `#b17d34` → russet `#9a6633` → brown `#80593a` | group a: yellow-green at the end of fruit-ripe, then ochre, amber, russet, brown; group b: green, yellow-green, ochre, then amber, russet, brown in the fall; group c: green until the last third, yellow-green, then ochre to russet while falling; shade as b |
| red-oak | fruit-ripe, autumn-colour, leaf-fall | late `#4d6634` → flush `#82933b` (was bronze `#77703a`) → golden bronze `#a8923a` (was `#8a6a3a`) → new amber `#c2923a` → new orange `#c97a32` → scarlet `#bb5a2f` → red `#9c3b2d`; low crown ends orange-brown `#aa7136`; all fall russet `#8b5a36` | top: golden bronze by the end of fruit-ripe, then amber, orange, scarlet, deep red; middle: one stop behind, ends scarlet; low: green, flush, amber, orange-brown; shade: ends amber (the calendar's yellow-brown), orange-brown while falling |
| horse-chestnut | fruit-ripe, autumn-colour, leaf-fall | summer `#3f662f` → dulled `#5f7636` (was olive brown `#6f6a35`) → new yellowing `#8d9d3c` → yellow `#c8a840` (was `#bfa246`) → new rusting `#b07e36` → rust `#8f5a2e` | low and inner zone ahead: yellow at the end of fruit-ripe, rust from the middle of autumn-colour; middle: yellowing, yellow, rusting; top and shade: dulled green, yellowing, yellow, rust only while falling |
| small-leaved-lime | autumn-colour | late `#476a34` → new yellow-green `#9cb649` → pale yellow `#cdbb55` → gold `#c9a23c` | upper tiers ahead (gold at the end), middle tier gold at the end, lower tiers and shade leaves pale yellow, sprouts at the stem yellow-green then pale yellow |

## Task 2: the lime's bare crown

New part `dome-twigs` (`domeTwigs()` in the generator): every 0.5 m along the outer two thirds of each limb and branch a thin twig of 0.7 to 1.5 m that rises outwards and arches over, every third one hanging below the limb; none reaches beyond the crown ellipsoid; 292 at 1:50, 192 at 1:100, 84 at 1:200, 33 at 1:500. Shown in dormant, bud-swell, leaf-out, fading in the first quarter of full-leaf while the pads fill, returning through leaf-fall (a bare twig between leaf pads would be wrong in summer). Before and after: `🗑️generated/f10/p1-lime-bare-before.png`, `p1-lime-bare-after.png`.

Honest result: the open gaps between the tiers are filled with fine twigs in elevation, front and plan, and the bare tree reads as one twiggy crown. It is still not the calendar's dense dome: the outline is the asset's, a broad cone with the tips of five limb tiers standing out, because the limbs themselves are level tiers; and the young leaves of leaf-out sit only on the old sprays (an organ on a twig that fades by share would hang in the air). The bark-grey blobs of the bare planar views (engine finding of f01) are still there, the one in plan is large.

## Checks and sheets

`proof.sh ABC check <asset>` on the file now in the catalog (2026-12-30; every check is newer than its file):

| Plant | Check | Tiles refused for memory | Sheets read | File |
|---|---|---|---|---|
| common-ash | rule findings 0, detached 0 (10:13) | full-leaf axonometric | A, B, C | 1.70 MB |
| european-beech | rule findings 0, detached 0 (10:20) | dormant (sheet A) | A, B, C | 2.43 MB |
| english-oak | rule findings 0, detached 0 (10:43) | none | A, B (C not opened: its stages are unchanged) | 1.41 MB |
| red-oak | rule findings 0, detached 0 (10:47) | none | A, B (C not opened) | 1.41 MB |
| horse-chestnut | rule findings 0, detached 0 (10:45) | none | A, B (C not opened) | 1.98 MB |
| small-leaved-lime | rule findings 0, detached 0 (10:46) | none | A, B, C | 1.61 MB |

Five-moment sheets read (`🗑️generated/f10/`): ash leaf-colour; beech autumn-colour, leaf-fall; English oak autumn-colour, leaf-fall; red oak fruit-ripe, autumn-colour, leaf-fall; chestnut fruit-ripe, autumn-colour, leaf-fall; lime autumn-colour; lime bare before and after (elevation, front, plan, 1:200, leaf-out, early full-leaf).

## What is left, honestly

- Lime: see Task 2 (cone-like outline of the asset's tiers, blobs of the engine finding, young leaves only on the old sprays). Solids at 1:50 in the bare stages rose by 292 (dormant census 1207 with the asset's own).
- Lime leaf-fall keeps the plain pale yellow → gold of f01; ash leaf-fall keeps each zone's end colour (no further course), as the calendar gives no browning.
- Horse-chestnut fruit-ripe: the low zone is a fairly vivid yellow-green at mid-stage; the calendar's "leaf edges browning, often mined" would be a mottled leaf, which one material a mass cannot draw.
- Red oak: the low crown ends orange-brown `#aa7136`, a brown by intent (calendar: orange-brown); the pink unfolding leaves of `flowering` read tan (not touched).
- Beech: the leader's single leaf ball stays green longest (it is in the shade tissue of the asset).
- The sheets C of the two oaks and the chestnut of this run were not opened; they show dormant, flowering, full-leaf and fruit-ripe, of which only fruit-ripe changed colour.
- Everything f01 lists as not perfect apart from colour is unchanged (ash buds and tufts are specks, oak limbs straight, chestnut elbows, style renditions with season twigs beside their limbs).
