# 🍁️ Report m02: the four maples

Scripts: `scripts/m02/{norway,field,sycamore,japanese}-maple.ts` (one a plant), shared `scripts/m02/maple.ts` (corymbs, tassels, samara bunches, cork sleeves, crown sets, swatches). Drafts are written to `🗑️generated/m02/<name>.json`; `node scripts/m02/<asset>.ts` without argument writes the catalog file.

**State: all four season files are written to the catalog (`…/<asset>/🍂️season/🔣️.json`, 1.0 to 1.2 MB each), but they are NOT proven by the engine.** See "Proof and open points" at the end.

## Shared decisions

- All four branch opposite: `ends` and `nodes` with `phyllotaxis: "opposite"`, a pair of shoots is one loft.
- `twigs` (grown branches, always shown) and `shoots` (last year's paired shoot ends) are two parts: shoots, buds and flowers show while the crown is bare or leafing out; the full crown hides the shoots (share 0 from full leaf to autumn colour), which keeps the leafed stages near the solid budget. Fruit and summer leaf tufts sit on `twigs` only, so nothing hangs on a hidden shoot.
- Drawings: the authored leaf silhouettes are per bone (`fol-limb-*`, `mvb-fol-*`, `crown-fol-*`), not per crown mass. A sun tissue split by ids leaves them unowned and the bare stages keep a green crown (seen in the first real sheet). They are now bound through `strokes` (ring maples: to the main sun tissue and the shade tissue; Japanese maple: `ink-leaf-*` to the leaf tissues, `ink-twig-*` to the hidden sticks).
- Autumn colour by three sun tissues that are not level bands (`crownSets`: top rings and one flank turn first, the lower crown last); every sun tissue has a share below 1 in autumn colour so the engine draws them from the body in their own colours.
- Leaf-out: leaf tufts at the shoot ends carry the stage; crown masses come in small (size from 0.2) and few.
- Samara bunch = stalk + one repeated wing sheet (2 solids, one organ); corymb and tassel = one solid.

## Per plant

### norway-maple
- Parts: twigs (200), shoots (171 pairs), buds (wine-red end buds), flowers (upright corymbs at the shoot ends before the leaves), tufts (five-lobed leaves), keys (bunches of three flat double samaras), litter, snow.
- Habit: ascending, `light 0.2`, upturned ends, spacing 0.9 m; scales 1:100/200/500 grown again coarser (150/75/30 branches); flowers stay as masses down to 1:500 so the bare crown reads yellow-green.
- Colours: buds `#7c3436`, flowers `#c2cc58`, autumn yellow `#d8b53c` / gold / orange-red in the part that turns first.

### field-maple
- Parts: twigs (210), shoots (short, at 62°, three nodes), cork (a pale flattened sleeve, one solid a branch, on the 11–36 mm stretches; shown while bare or leafing out), buds, flowers (loose upright corymbs with the leaves), tufts (blunt five-lobed, 8.5 cm), keys (wings in one line, flushed red before brown), litter, snow.
- Habit: dense, wide-angled, straight ends, spacing 0.6 m, several stems of the asset.
- Calendar order kept: leaf-out before flowering.

### sycamore-maple
- Parts: twigs (200, heavy, upturned), shoots (one stout pair an end), buds (green, 15 mm), flowers (hanging tassels 10–20 cm after the leaves), tufts, keys (four double samaras down a 14 cm stalk, wings at a right angle, staying dry into winter), litter, snow.
- Colours: modest autumn `#b9a04a` to `#9c8145`; late-summer leaves dulled (tar spot).

### japanese-maple
- Wood of the asset is authored as polyhedra: read through `tubed` of `scripts/m01/lib.ts` (true centre lines). The asset's straight stalks into the clusters (`twig-*`) are a hidden tissue `sticks`, replaced by grown sprays; at 1:500 the sprays are those stalks themselves.
- Parts: twigs (230 fine level sprays), shoots (paired, 40° forks), buds (the two end buds as one bar across the shoot end), flowers (small drooping purple-red clusters), tufts (pairs of seven-lobed leaves hanging half folded, the leaf-out at every scale), keys (two small double samaras, wide angle, red-tinged), litter (red ring), snow.
- Tissues: outer/inner single leaves, outer/inner clusters, shade, sticks; outer turn first (orange → scarlet → crimson). No `fruit-ripe` stage in the calendar: samaras ripen within full leaf.
- The asset alone has about 1490 solids at 1:50 (1340 single leaves): leafed stages are far above 700 whatever the parts do.

## Sources

Checked in this session (Wikipedia, read 2026-12-30): https://en.wikipedia.org/wiki/Acer_platanoides (corymbs of 15–30 before the leaves, wings 3–5 cm approaching 180°, buds shiny red-brown, autumn yellow, occasionally orange-red), https://en.wikipedia.org/wiki/Acer_campestre (erect clusters 4–6 cm as the leaves open, wings at 180°, 2 cm wing, five blunt lobes), https://en.wikipedia.org/wiki/Acer_pseudoplatanus (green buds 0.5–1 cm with dark edges, pendulous panicles 10–20 cm after the leaves, wings 2–4 cm near a right angle, tar spot), https://en.wikipedia.org/wiki/Acer_palmatum (small cymes, red or purple sepals, samaras 2–3 cm, 5–9 lobes).
Taken from the habitat files without re-reading: their `calendar` descriptions and references (LWF Wissen 77 for the corky twigs of the field maple, NC State toolbox, Trees and Shrubs Online for A. palmatum).
Not sourced, my own estimate: twig colours, branching angles, cork height, bunch sizes, the paired end buds of A. palmatum as a bar.

## Defects and friction (not mine to fix)

- Check, `🔨️modules/🍂️season/🩺️check/🟦️.ts:176`: the static attachment rule tests each part against the asset alone (blocker g1-m03-579).
- Kit `buds`: a bud raised to exactly the feature measures 10.0 mm and fails "below the printable 10 mm"; I give widths 0.5 mm above the feature instead.
- Kit `readPlant` reads polyhedron wood as the long axis of its box (wrong radii for the Japanese maple); `tubed` of m01 corrects it and belongs in the kit.
- Direct preview runs were stopped by the memory warden three times (10 min lost) before `render.sh` existed.

## Proof and open points

What is proven:
- Schema and tissue rules with a third-party validator: `scripts/m02/schema.py` (python `jsonschema`, oracle venv `staffage-oracles/schema`) on the four catalog files: all `ok` (schema valid, tissues disjoint, every leaf solid and every leaf shape of the drawings owned by a tissue, every stage lists every tissue, materials and parts known).
- Engine check `--static`, run once on earlier drafts (before the `strokes` and `crownSets` changes): only the per-part attachment lines (known rule defect) and the bud rounding, since fixed, remained.
- One real engine sheet (norway-maple, dormant, 1:50 elevation, `🗑️generated/m02/nw-c/`): it showed the full green crown in winter rest. Cause found (leaf shapes of the drawings owned by no tissue) and fixed in all four files; **the fix has not been seen in a real sheet**.
- Looked at with the engine-free look of m06 (`scripts/m02/look.sh`, pictures `🗑️generated/m02/lk-*.png`): all four plants at 1:50 elevation in dormant, leaf-out, a flowering or full-leaf stage, autumn colour or leaf fall; norway plan and 1:500; japanese 1:100; crops of twigs with flowers, cork, buds. This look does not draw the authored drawing shapes and only approximates shares and sizes.

What is NOT done (modeller-brief step 7, guide section 7):
- No full engine check (`--attach`, pipeline) of the final files. No real sheets of the final files at any scale or viewpoint; no front, axonometric, snow or style sheet. My queued checks and sheets (`--static --attach` of the four files; sheets `nw-d`, `nw-e`, `fm-a`, `sy-a`, `jp-a`) were never served: the coordinator reset the queue at 03:41 for one central pass over the catalog files (blocker g1-m03-592). Nothing of mine is pending; the drafts in `🗑️generated/m02/` are byte-identical to the catalog files and no longer needed.
- Census at 1:50 (largest share of every course, so transitional stages are overstated): norway 664–822 in steady stages, 1087 leaf-out; field 673–825, 1192 flowering; sycamore 581–860, 1082 leaf-fall; japanese 702–754 bare, about 1800 leafed (asset alone 1490). Above the 700 guide in the leafed and transitional stages.
- `🗑️generated/m02/` is not cleaned (a removal with a variable path was refused by the harness): old drafts `norway2.json`, `norway3.json`, sketches and logs can go.

Doubts to check in the first real sheets:
- Whether binding all per-bone leaf silhouettes to the main sun tissue draws the summer crown as authored and the thinned stages from the body without a jump at the stage borders.
- Japanese maple: the `fol-*-body` shapes of the hidden `twig-*` sticks, and whether hiding the sticks leaves the single leaves attached in the leafed stages (`--attach`).
- Shoots switch off at the begin of full leaf and on at the begin of leaf fall (hidden by the crown at size 0.92–1; may show as a pop at the crown edge).
- Grown branches still have some long thin whips (norway, field); a few branches are thicker than the limb end they continue.
- Scripts live in `scripts/m02/` (brief) rather than `scripts/<asset>.ts` (guide); `japanese-maple.ts` imports `tubed` from `scripts/m01/lib.ts`.
