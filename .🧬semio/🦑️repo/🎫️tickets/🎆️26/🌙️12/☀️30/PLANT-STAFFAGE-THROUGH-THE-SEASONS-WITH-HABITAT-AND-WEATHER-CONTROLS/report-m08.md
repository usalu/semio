# 🌸️ Report m08: saucer-magnolia, common-lilac, hydrangea, shrub-rose

Scripts: `scripts/m08/{saucer-magnolia,common-lilac,hydrangea,shrub-rose}.ts` (each writes `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`), shared `scripts/m08/lib.ts`, quick look `scripts/m08/look.ts` (via `look.sh`), sheets `scripts/m08/sheet.sh`, check `scripts/m08/check.sh`.

## One decision for all four

All four are authored in blossom, and weather can only act on tissues (solids of the asset), never on parts. So the authored blossom stays the blossom in every stage (tissue `blooms` / `panicles` / `heads`), and frost, drought and snow brown, shrink and whiten it. To keep it from hanging in the air once the leaf masses are gone, `lib.ts` `spurs()` grows one shoot from the nearest wood to the foot of every authored flower (72 goblets, 33 panicles, 20 heads, 55 blooms at 1:50, fewer at the coarser scales as the asset has them). Buds, young panicles, capsules and hips sit on the ends of exactly these shoots, so a bud becomes its flower and a flower its fruit at the same place.

## saucer-magnolia (8 stages)

- Parts: `twigs` (grown through the leaf masses, upturned ends, plus a shoot to every goblet and 14 into the open heart of the crown), `buds` (furry, 27 by 12 mm, at 142 shoot ends), `opening` (purple-pink pointed bud on every goblet foot), `flowers` (1:500 only), `leaf-tufts` (obovate, 13 by 7 cm), `cones` (20, nodding, 55 mm), `tepal-litter`, `litter`, `snow`.
- Tissues: `upper-leaves` / `lower-leaves` (split as the drawings group them: bones `fol-1..4` and `fol-l1..4`), `shade-leaves`, `blooms`. The upper crown turns tan first, the lower stays pale yellow; leaf fall opens the crown from the top.
- Scales: 1:50 everything; 1:100 buds drawn 36 by 21 mm, cones 65 mm; 1:200 wood, goblet shoots, opening buds, litter patches; 1:500 leaders and one flower mark per leader (the asset has no goblets there).
- Weather: frost browns and shrinks the goblets and blackens unfolding leaves; snow whitens goblets and upper leaves; drought scorches and thins the leaves.

## common-lilac (6 stages)

- Parts: `twigs` (stiff, upright, a narrow V of two end shoots because the end bud is missing), `suckers` (14 whips at the foot), `buds` (two plump buds side by side at 80 shoot ends), `panicle-buds` (knobbly green-purple cone on every panicle foot), `flowers` (1:500 only), `leaf-tufts` (heart-shaped, two opposite pairs), `capsules` (rachis with two rings of capsules, one organ per panicle), `litter`, `snow`.
- Tissues: `top-leaves`, `mid-leaves`, `shade-leaves`, `panicles`. In `flowering` the lobes stay at 0.85 to 0.92 of their size so the authored panicles stand further out of them.
- Scales: 1:500 draws the seven stems and one leader per crown mass as slender outlines, because the asset has only the root collar there.

## hydrangea (7 stages)

- Parts: `canes` (a stalk into every head, short side canes, 16 basal canes), `buds` (fat green, end and opposite pairs), `heads` (1:500 only), `leaf-pairs`, `litter`, `snow`.
- Tissues: `top-leaves`, `low-leaves`, `shade-leaves`, `heads`. The heads run green and small (`full-leaf`), blue (`flowering`), antique (`fading`), brown (`autumn-colour`), papery tan at 0.84 of their size through `leaf-fall` and `dormant`, and drop during `leaf-out`.
- Weather: frost removes half the heads and browns the rest (buds on old wood); drought makes leaves and heads limp and grey; snow whitens the heads as caps.

## shrub-rose (7 stages)

- Parts: `laterals` (thin nodding side shoots and a stalk to every bloom, true 4 to 9 mm, slender), `prickles` (170, hooked back, 1:50 only), `sprouts` (red-bronze shoots with five-leaflet leaves), `hips` (one on every flower stalk: green, orange-red, dark in winter), `litter`, `snow`.
- Tissues: `leaves`, `blooms`. Buds are the authored blooms at 0.3 to 0.5 of their size, green to pink.
- The dead leaf stalks of the calendar's `dormant` are below the printable feature at every scale and left out.

## Proof

State of the four catalog files (written by the scripts, last run 03:50):

| plant | file | most solids in a stage at 1:50 | parts at 1:50 / 1:100 / 1:200 / 1:500 (solids) |
|---|---|---|---|
| saucer-magnolia | 704 kB | 728 (`late-flowering`, `leaf-fall`) | 904 / 496 / 113 / 58 |
| common-lilac | 565 kB | 720 (`leaf-fall`) | 818 / 371 / 70 / 24 |
| hydrangea | 267 kB | 366 (`leaf-out`) | 366 / 109 / 29 / 29 |
| shrub-rose | 496 kB | 684 (`budding`) | 629 / 287 / 129 / 14 |

- File rules (schema, semantic rules, swatches, sizes against the 0.2 mm feature): clean for all four with the check's own functions at 03:05, before the rule "only through `render.sh`" came. Left: only the per-part attachment rule described under open points (it also fails the kit's ash).
- Attachment at every eighth of every stage at 1:50, same run: magnolia, lilac and rose clean except fallen leaves; hydrangea one leaf pair (`pair-019`) in `leaf-out`. Not rerun after the last changes (litter rings, colours, 1:500 wood of the magnolia, more 1:200 wood of the lilac, leaf-tuft counts); 1:100, 1:200 and 1:500 were never checked for attachment.
- `scripts/m08/seams.py` (end of each stage against the begin of the next): the steps left are the ones named in the notes (blooms begin at 0.12, tepal litter 0.8 to 0.2, heads 0 to 0.25, buds 0 to 0.25) and one colour step of the lilac top leaves from `fruit-ripe` to `leaf-fall`.
- Official sheets seen: only the four baselines of the assets (1:50 elevation) and one magnolia sheet of four stages, which showed that the leaf tissues did not match the drawn shapes; fixed by splitting them as the drawings group them. My later sheet and check requests were answered by the render server with "QUEUE RESET by the coordinator … Do not submit this again", so no official sheet of the present files exists from my side.
- Seen instead with `look.ts` (the engine's seasoned bodies, rasterised by me, no authored line drawings; kept in `🗑️generated/m08/`): all stages at 1:50 in elevation and axonometric for lilac, hydrangea and rose and in elevation, plan and axonometric for the magnolia (`look-*.png`); magnolia at 1:100, 1:200, 1:500 (`sc-mag-*.png`, the 1:500 before its wood was redone, the new wood only as sketch `sk-mag-500.png`); lilac at 1:200 and 1:500 (`sc-lil-*.png`).
- Not seen at all: front view of any plant; hydrangea and rose below 1:50; lilac at 1:100; snow, frost and drought on any plant; any style rendition; the present state after the last changes listed above.

## Sources

- North Carolina State University Extension, Plant Toolbox: Magnolia × soulangeana, https://plants.ces.ncsu.edu/plants/magnolia-x-soulangeana/ (silky hairy end buds under an inch; flowers before the leaves, white inside, pink-purple outside; late frost kills flowers; leaves alternate, obovate, 3 to 6 in, yellow-brown before dropping; cone-like fruit about 2 in with red-orange seeds; bark smooth grey; stems brown with grey lenticels; multi-trunked).
- NCSU Plant Toolbox: Syringa vulgaris, https://plants.ces.ncsu.edu/plants/syringa-vulgaris/ (terminal panicles usually in pairs, up to 8 in; capsules about 3/4 in, green then brown, in panicles at the branch tips; leaves opposite, heart-shaped; powdery mildew in summer; young stems lustrous brown, older grey; multi-stemmed, upright, suckers).
- Wikipedia (en): Syringa vulgaris, https://en.wikipedia.org/wiki/Syringa_vulgaris (panicles 8 to 18 cm; brown capsule 1 to 2 cm; leaves 4 to 12 cm in opposite pairs; shoots from the base).
- NCSU Plant Toolbox: Hydrangea macrophylla, https://plants.ces.ncsu.edu/plants/hydrangea-macrophylla/ (stems from the ground, rarely branching; bark light brown or tan; leaves opposite, toothed, 4 to 8 in; blue on acid, pink on alkaline soil; flowers on old wood; flowers dry well and last).
- Wikipedia (en): Hydrangea macrophylla, https://en.wikipedia.org/wiki/Hydrangea_macrophylla (opposite leaves to 15 cm; mophead of sterile four-part flowers; colour and aluminium).
- Wikipedia (en): Rose, https://en.wikipedia.org/wiki/Rose (sickle-shaped hooked prickles; leaves alternate, pinnate, 5 to 9 leaflets, 5 to 15 cm; hips mostly red; mostly deciduous).
- Not read on a page, taken from the habitat calendar and site notes of the four plants (botany-3): the paired end buds of the lilac, the winter persistence of hydrangea heads, frost on hydrangea buds and its wilting, bud and hip sizes of the rose. Where NCSU gives the magnolia bud as under an inch and the calendar 2 to 3 cm, I drew 27 mm.

## Open points

- Engine, `S/🔨️modules/🍂️season/🎚️state/🟦️.ts` `appearancesOf`: weather factors act on tissues only, a part can only be added. So at 1:500, where the flowers of magnolia, lilac and hydrangea are parts (the asset has none), frost does not brown them.
- Check, `S/🔨️modules/🍂️season/🩺️check/🟦️.ts` line 176 (`detached(asset, body, scale.body, …)`): the file rule tests every part alone against the authored body, so a bud on a twig of another part "touches neither the plant nor an attached part"; the kit's own `common-ash.ts` fails it the same way. The stage rule (`detachmentIssues`) is the true one; I went by it.
- Check, same stage rule: fallen leaves (role `ground`) are reported as detached whenever a ring does not reach the root collar. Mine are (`litter-…`, `tepal-…`); they lie on the ground.
- Kit, `scripts/kit/🟦️.ts` `grow`: the outer part of a parent is bent (`lifted`) after its children forked, so order-2 twigs start up to 10 cm beside their parent (23 of 134 on the magnolia). `lib.ts` `rooted()` moves the first point onto the nearest centre line; the kit should do it.
- Engine, part pivot `base`: an organ that also touches an authored leaf mass can get its pivot there; one hydrangea leaf pair (`pair-019`) then leaves its cane while it is small in `leaf-out`.
- Calendars: no stage is missing for these four. `full-leaf` of the magnolia and the lilac lasts months, so courses in it are slow; shed tepals and faded panicles therefore make a small step at its begin instead of lingering.
- The lilac asset buries most of its 33 panicles in the leaf lobes; I only held the lobes at 0.85 to 0.92 in `flowering`. More panicles would have to be authored in the asset.
