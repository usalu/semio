# 🍂️ Finisher p1: colour courses and open points of the eighteen deciduous trees

Three parts: the six plants of f01 are in `finish-p1-a.md`, the six of f03 in `finish-p1-b.md` (both written by forks of p1, their results checked again here), the six of f04 below. Shared: `scripts/kit/🟦️.ts` (`look` takes a material course of 2 to 9 stops), `scripts/f01/joins.ts` (the end of a stage is the last stop), `scripts/p1/five.sh <asset> <stage> [:flag]` (a stage at 0, 0.25, 0.5, 0.75, 1 on one sheet through `scripts/f10/progress.sh`), `scripts/p1/stack.mjs` (several sheets in one picture).

## State of all eighteen (2026-12-30, 11:05)

Every catalog file is the one its generator writes; every `proof.sh ABC check` is newer than its file: **rule findings 0, detached 0 for all eighteen**; `joins.ts`: 0 joins open for all eighteen.

| Plant | Check | Plant | Check | Plant | Check |
|---|---|---|---|---|---|
| common-ash | 10:13 | norway-maple | 10:31 | multi-stem-birch | 10:54 |
| european-beech | 10:20 | field-maple | 10:38 | black-alder | 10:53 |
| english-oak | 10:45 | sycamore-maple | 10:44 | lombardy-poplar | 10:58 |
| red-oak | 10:47 | japanese-maple | 10:42 | weeping-willow | 11:02 |
| small-leaved-lime | 10:46 | sweetgum | 10:40 | ginkgo | 11:04 |
| horse-chestnut | 10:43 | tulip-tree | 10:22 | london-plane-pollarded | 10:59 |

Sheets read: A, B, C of all eighteen (the C sheets of the oaks and the chestnut and B/C of field maple, B of sycamore maple, which the forks had left unread, were read afterwards), and the five-moment sheet of every changed stage.

## The six of f04 (`scripts/<asset>.ts`)

| Plant | Stage | Sequence (hex) | Zones |
|---|---|---|---|
| ginkgo | autumn-colour | sun `#6f9d45` → new lime `#a9c443` → pure yellow `#dbbb3d` | sun clumps yellow at two thirds; shade clumps one stop behind (`#557f3c` → sun green → lime → yellow); rosettes hold lime longest |
| multi-stem-birch | autumn-colour, leaf-fall | flag `#809444` → new lime `#b2c04a` → new clear yellow `#e4cb42` → gold `#dcae36` | tops and odd branches run the whole sequence; arms and even branches stay dark, then flag green, yellow-green `#9aa648` at the end and pass lime and yellow while falling |
| lombardy-poplar | autumn-colour, leaf-fall | green `#4f8040` → new lime `#b4c64c` → butter yellow `#dcc24e` → gold `#d3b244` | top third butter yellow at two thirds; early lot one stop behind, ends gold; late lot green until the last third, yellow-green at the end, lime and butter while falling |
| weeping-willow | autumn-colour, leaf-fall | green `#7c9c58` → new pale lime `#b5c462` → pale yellow `#d2c45e` (was `#c6b85c`) | early tresses pale yellow at two thirds; mid tresses green, then yellow-green; late tresses stay green ("part still green") and turn through lime while falling |
| london-plane-pollarded | autumn-colour, leaf-fall | sun `#5d8438` → olive `#96994a` → dull yellow `#b9a548` → new ochre `#b48f42` → tan `#9c7745` | early brooms dull yellow at two thirds; late brooms green, olive at the end; hearts through late green and yellow to tan (was a straight shade-green to tan) |
| black-alder | — | stays green, as the calendar says: dark `#3b5a31` to blackish olive `#434a30` only in the second half of leaf-fall | — |

Swatches of the five styles for every new material through the swatch helper of its generator.

Open points of f04 that were in the data:

- **Alder leaf fall thinned**: the carried masses now go `1, .92, .78, .6, .42, .26, .12, .04, 0` instead of staying closed until the last quarter; the leaning masses are gone by the middle. Seen at 0.25 (gaps), 0.5 (half open, wood shows), 0.75 (a dozen masses). Leaf-out likewise: carried masses from the middle on one by one instead of 80 % in one step.
- **Ginkgo leaf-out**: the cores come one by one from the middle of the stage at 0.7 of their size and grow to full size before their lobes come (1:500 keeps them: checked on `flowering :500`); rosettes grow faster. Honest: a core is still a whole clump of 1 to 2 m that appears beside rosettes of 20 cm; only the asset could give smaller units.
- **Willow leaf-out**: the leaf tissues are split into what lies on the boughs (`canopy-*`: arches, inner fill, fringe; never resized) and what hangs (`curtains-*`: the sprays with their strand lines, pivot `base`). The canopy comes piece by piece in the first half of flowering, then the curtains grow down from their boughs from 0.3 to full length. In leaf fall the curtains go first, the canopy last. Honest: the canopy pieces still arrive whole (47 pieces), and at mid-stage the tree is a closed lid over strands. One spray (`tress-c15-spray-1`) was listed detached at size 0.4 in an earlier timing (the pivot finding of f04 in `engine-findings.md`); with the final timing the check is 0 at its nine moments, between them that spray may still leave its whip for a moment.
- **Plane, found on the way**: the drawn sun shapes (`fol-…`, `s-…-body`) carry other ids than the solids, so neither sun tissue dressed them: in elevation the brooms stayed summer green through autumn while one redrawn mass turned. Bound by whole ids through `strokes`; autumn now shows on every broom in every view.
- Joins closed that f04 had left: tufts, rosettes, sprigs, catkins and the ginkgo carpet that began a stage at share 0.3 to 0.8.

## What is left, honestly

- Lime (part a): the bare crown is now twiggy between the tiers (292 `dome-twigs`), but its outline is still the asset's broad cone of tiers, not a dense dome; the engine's bark-grey blobs in the bare planar views remain; +292 solids in the bare stages.
- Willow and ginkgo: see above; the units that arrive are the asset's, whole.
- Chestnut: low zone a vivid yellow-green at mid fruit-ripe. Norway maple: orange-red, no pure red set. Tulip tree: inner shade mass brownish gold at the end of autumn. Sweetgum 1:500: one crown shape, so one colour (orange); in leaf-fall at 1:500 the leader and some limbs vanish (engine, line in `engine-findings.md`).
- Shade masses carry the asset's hatch, so a yellow shade clump (ginkgo, end of autumn) reads darker than the sun clump of the same material.
- Poplar: masses still appear at 0.75 to 0.9 of their size (not asked, not touched). Leaf-out stays specks at tree size on the maples.
- Tiles refused for memory by the proof (not by the data): ash `full-leaf axonometric`, beech `dormant`, sycamore `dormant axonometric`, Japanese maple `flowering aquarell`.
- Engine findings of f01, f03 and f04 that are not marked fixed are unchanged (1:500 green stems of the birch, ginkgo 1:500 trunk green under the crown, style renditions).
- Once, while looking for a failing call (zsh did not split `"$asset $stage"`), `progress.ts` was run for one tile outside a slot; everything else went through `proof.sh` and `progress.sh`.
- The five-moment sheets `🗑️generated/f10/p1-*.png` that the three parts name (also the lime before and after) are removed as generated output; `scripts/p1/five.sh <asset> <stage>` draws any of them again. The proof sheets in `🗑️generated/proof/` are kept.
