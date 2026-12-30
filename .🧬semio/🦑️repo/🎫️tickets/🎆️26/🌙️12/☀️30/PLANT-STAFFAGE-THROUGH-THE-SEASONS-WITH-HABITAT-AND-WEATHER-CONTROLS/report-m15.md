# 🌻️ Report m15: sunflower, maize-row, grapevine-row

Scripts: `scripts/m15/` (`lib.ts` meshes, one script per plant, `sheets.ts`/`sheets.sh` several sheets in one slot). Each script writes the catalog season file, or a draft when given a path.

## Method for crops

- A young stage is a body of its own size: every plant is ONE closed multi-shell `polyhedron` on the lowest bone of its stem, so `size` with pivot `base` resizes the whole plant about its foot (seedling 0.5→1, and so on). Stem, leaves and bud of the bud stage and of the shooting maize are the meshes of the plant's own solids at each scale, joined, so the last young stage runs into the authored plant.
- From the authored stage on the plant ages by tissues (colour courses) and by parts that replace organs whose pose changes: nodding sunflower heads, limp leaves, hanging maize ears, broken leaves.
- Botanical facts: the calendar descriptions of the habitat files and their references (NDSU sunflower production guide, NCSU Plant Toolbox, RP Darmstadt Rebschutzbroschüre; ids `ndsu-sunflower`, `ncsu-zea-mays`, `ncsu-vitis-vinifera`, `rp-darmstadt-2026` in the habitat files). No further source was fetched; organ sizes not in the calendar (cotyledon 3 to 4 cm, bract 5 cm, husk 20 to 27 cm, spur 65 mm, cane 1 m) are my estimates and are marked as such in `decisions`.

## State of proof (honest)

| Plant | File | `--static` | Full check | Real sheets looked at | Sketch (own, shaded triangles) |
|---|---|---|---|---|---|
| sunflower | 1407 kB | 0 failures | 8 states x 4 scales, 0 failed (draft before the last neck tweak) | 1:50 front, elevation, plan, axonometric; 1:100, 1:200, 1:500 elevation and plan | - |
| maize-row | 1582 kB | 0 failures (draft before the leaf clamp) | not run | none (queue reset) | 1:50 elevation, front, plan, all stages |
| grapevine-row | 2930 kB (limit 3072) | 0 failures (draft before leaf outline, patches, flowering course) | not run | none (queue reset) | 1:50 elevation all stages, front 9 states |

Not done: full check of maize and vine, `--attach` on the final files, real sheets of maize and vine, 1:100 to 1:500 of both, snow, drought, frost and a style sheet of all three. The central pass has to show these; the vine patches and the hanging maize ears are the likeliest attachment findings.

## sunflower

- Tissues: stems (`stem-`, `petiole-`), necks, leaves-lower (leaf 2 to 5), leaves, rays, discs.
- Parts: stubs, litter, seedlings (20 cm mesh, size 0.5→1), young-plants (1.2 m, 0.3→1), budded-plants (own stem and leaves plus upright bud, 0.55→0.95), floret-ring (shrinks rim to centre in flower), heads-nod/faces-nod and heads-droop/faces-droop (bent neck, back green→lemon→brown, seed face, bracts, ray tatters), limp-leaves (hang from the petiole ends, lowest three gone), snow.
- Flowering: rays 1.3→1.8 (a third of the disc and more). Seed filling and ripe: authored heads off, nodding parts on.
- Doubt: `ids` are prefixes, so `leaf-1-1` cannot be told from `leaf-1-10`…`-16`; the lowest leaf stays in the upper tissue and yellows late. An exact-id match in `Tissue.ids` would fix it.
- Doubt: the seed face part passes the static rule only because its rim leans on the stem (see engine note).

## maize-row

- Tissues: stalks, braces, shanks, leaves-lower (1, 2), leaves, ears, silks (`ear-N-3`), tassels.
- Parts: stubs (frayed, on the authored brace roots), litter, seedlings (0.4→1 of 20 cm), knee-high-plants (0.5→1 of 0.7 m funnel), shooting-plants (own stalk and leaves plus spindle, 0.5→0.85, light→dark green), ripe-husks (bent shank, five opened husks), ripe-cobs (golden, tip down, against the stalk), broken-leaves (one per leaf bone, snapped and hanging), snow.
- Milk-ripe: ears 1→1.2, silk brown, tassel faded, lowest leaves yellow. Ripe: authored ears and lower leaves off, upper leaves cross-fade to broken ones (hash order: for a few eighths a leaf can show both or neither).

## grapevine-row

- Tissues: canopy (with `canopy-` vein strokes), berries.
- Parts: spurs (two-bud, every 12.5 cm), ties, buds (woolly, with a sap bead at the cut: bleeding), leaf-tufts, shoots (60 cm mesh with five-lobed leaves and green clusters, 0.33→1 in shooting, 1→1.6 in flowering), flower-clusters, bunches (about fifty berries, green→blue-black), turning-leaves and red-leaves (ovals on the wall faces), canes (stand after leaf fall, pruned away through the dormant stage), fallen-leaves, snow.
- Decision: the calendar says spur-pruned cordon, so winter shows spurs on tied cordons and the canes leaving, not a cane bent to the wire (Guyot). Say so if the Guyot picture is wanted: it contradicts the habitat text.
- Doubt: flowering mixes my leafy shoots with the authored ellipsoid lobes (canopy share 0→0.7); the change of drawing manner at fruit-green is visible. Leaf fall drops whole lobes.
- Doubt: 2930 kB is 5 % under the limit; leaves are 30 to 40 vertex plates.

## Engine notes (one line each)

- `🩺️check/🟦️.ts` line 176: the static attachment rule tests each part against the authored body alone, the brief says "the plant or another attached part"; a part that sits on another part (seed face on the head back, bud on a spur) fails although the per-state rule (line 212) accepts it.
- `Tissue.ids` prefix match cannot select `leaf-1-1` without `leaf-1-10`.
- Weather parts show in every stage, so snow can only lie on what every stage has (hill, ridge, posts, cordons): no snow on heads or stubble tops.
- brief.md "Other heavy commands: `repo capacity run … -- repo tools exec bun --`" is refused ("cannot be started through a runner"); `repo capacity run --memory=700 -- <bun> <script>` works but waited 21 minutes.

## Process notes

- Before the render rule I started bun directly on preview, check and my sketch (through slot.sh at first, the sketch without); several were stopped with 143. After the rule: only `render.sh` and `repo capacity run`. I removed my `sheets.ts`/`sheet.sh` wrappers, stopped my queued preview batch at the reset and deleted its one waiting job file.
- `scripts/m15/sketch.ts` uses the engine transform and is over the "few seconds, 300 MB" allowance: run it only through `sk.sh` (capacity grant).
