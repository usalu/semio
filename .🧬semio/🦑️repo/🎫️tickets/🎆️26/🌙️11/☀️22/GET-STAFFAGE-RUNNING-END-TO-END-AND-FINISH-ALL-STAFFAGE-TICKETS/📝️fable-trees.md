# Lane fable-trees: fig-tree and honey-locust bodies, drawings and poses

Date 2026-12-13. Paths: `T` = this ticket folder, `C` = `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog`.

## Result

Both trees pass the silhouette guard in every pose and every scale, the check CLI prints `✓`, and whole-asset validation is clean. All proofs ran on the live catalog; the live files equal the `landing/` copies.

| Check (live catalog) | fig-tree | honey-locust |
| --- | --- | --- |
| `measure.ts --poses` rows (4 scales x 4 poses) | 16 of 16 PASS | 16 of 16 PASS |
| Before (same command) | 8 FAIL | 11 FAIL |
| Check CLI | `✓ fig-tree (1/1)` | `✓ honey-locust (1/1)` |
| `r3-validate.ts --volumes` | VALID: schema 0, validateAsset 0, checkVolumes 0 | VALID: schema 0, validateAsset 0, checkVolumes 0 |
| Body box in the default pose, every scale | 7.5906 to 7.5907 x 5.7060 x 7.4255 m | 11.1459 to 11.1461 x 15.0000 to 15.0005 x 12.3152 m |
| `dimensions` (unchanged) | 7.59 x 5.706 x 7.426 m | 11.146 x 15 x 12.315 m |

In every row after the change the view IoU is 1.000 and the boundary distance is 0 to 0.0187 m (limit: two smallest features, 0.015 m at 1:50 where the distance is 0).

## What was wrong

1. Box. Only the 1:200 body matched `dimensions`. At 1:500, 1:100 and 1:50 the outermost foliage clusters ended up to 0.18 m short of or beyond the box (fig-tree 1:500 was 7.717 x 5.759 x 7.488 m, honey-locust 1:500 depth 12.492 m).
2. Poses. The front and plan drawings were flat shapes (ellipses, paths, capsules) drawn at one depth, so they were right in one pose only. At 1:500 the crown was one fixed outline on the leader bone, while the body solids moved with their limbs: in storm the drawing and the body parted (honey-locust 1:500 storm IoU 0.676).
3. Looks. Honey-locust 1:500 plan had two see-through diamonds (0.188 and 0.176 m2) between the crown masses. Honey-locust 1:50 front carried the top foliage on a bare stretch of leader about 4 m long.

## What changed

`dimensions` were not touched; the 1:200 body and the drawings already agreed with them, so the other scales were brought to the 1:200 box.

Both trees:
- The tip clusters that set the box were moved by 2 to 96 mm at 1:500, 1:100 and 1:50 so that every scale has the 1:200 box. At 1:50 the texture marks of a moved cluster moved with it.
- At 1:500 every crown solid is now written in the rest frame of the leader bone and carried by its own limb with skin weight 1. The single `crown` shape in elevation, front and plan became a `body` shape of all crown solids, so it is one outline that follows every pose.
- At 1:200, 1:100 and 1:50 every foliage and limb shape that stood for a body part became a `body` shape of its own solids. Root flare, texture marks and hatches stayed as authored.
- `volumes.500.decisions[0]` (en and de) says that the crown solids are in the leader frame and carried by their limb.

Honey-locust only:
- The leader spray `cl-leader-high` moved 0.95 m up the last leader segment at 1:200, 1:100 and 1:50, so the leader carries four sprays at even steps and no bare 4 m stalk. With it moved: anchor `tp-sun-6`, thermal emitter `th-tp-sun-6` (all four scales) and the wind load `wind-leader-3` (every pose, by half the distance).
- 1:500 plan: masses `m-main-4-a` and `m-main-2-a` grew 0.45 m toward the centre; the two diamonds are closed (0 enclosed holes).
- 1:500 top: `m-top-a` is the core spray alone (7.55 to 9.45 m), `m-top-b` covers the two sprays of the last leader segment (12.0 to 15.0 m). A first version with a longer `m-top-a` failed `volumes-cross-scale` (IoU 0.854, p95 distance 712.5 mm against 543.8 mm allowed); the asset was reshaped, no rule was changed.

## Drawings looked at

Rendered with the export CLI (`realistic`, `dark-line`, PNG 1400 px) from the live catalog: per tree 1:500 plan, elevation, front, storm elevation, axonometric; 1:200 plan; 1:100 elevation; 1:50 front calm and storm, axonometric.

- Fig-tree: 1:500 is one crown outline in all views and leans with the storm pose (height label 5.79 m in storm against 5.71 m calm). 1:50 front shows clusters on their limbs; the 1:50 axonometric shows the cluster bodies.
- Honey-locust: 1:500 plan is one closed outline without diamonds. 1:50 front shows four sprays up the leader; the longest bare stretch is about 1 m. Storm rows follow the bent limbs.

## Evidence commands

All under `repo capacity run --memory=700 --language=en --`, one step per grant (`T/🧰️fable-trees/steps.sh <bun> <tag> C 700 [slug...]`):

- `bun T/🧰️fable-trees/extents.ts <out.jsonl> default C fig-tree honey-locust`
- `bun 🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --catalog C --asset <slug>`
- `bun T/🧰️fable-trees/measure.ts --catalog C --poses <slug>` (the guard of ticket ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE with a catalog argument; same box test and row gates)
- `bun r3-validate.ts --file C/🌳️vegetation/<slug>/🔣️.json --volumes` (in ticket 11/14 PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE)
- `python3 T/🧰️fable-trees/plan.py` for enclosed plan holes
- `sh T/🧰️fable-trees/render.sh <bun> C "<slug> <scale> <pose> <viewpoint> dark-line" ...`

## Files

Changed (catalog):
- `C/🌳️vegetation/fig-tree/🔣️.json`
- `C/🌳️vegetation/honey-locust/🔣️.json`

Created in `T/🧰️fable-trees/`: `apply.py` (the edit, with every shift in `SPEC`), `geo.py`, `plan.py`, `extents.ts`, `measure.ts`, `verify.sh`, `steps.sh`, `render.sh`, `stage.sh`, `land.sh`, `final.sh`, `before/🌳️vegetation/{fig-tree,honey-locust}/🔣️.json`, `landing/🌳️vegetation/{fig-tree,honey-locust}/🔣️.json`.

## Left open

- Section 3 plants and the honey-locust islands: done in the second pass, see below.
- The catalog suite `🧪️tests/🧊️catalog-silhouette` and the three-views guard were not run as suites; only the two assets were measured.
- The renders were made through a scratch copy of the staffage modules, because the live export CLI did not load at that time: `🔨️modules/🧊️volume/🟦️.ts` imported `colourChannel` and `nodeChannels`, which `🎞️clips/🟦️.ts` no longer exports, and the importer flipped between a new and an old version (46840 and 41304 bytes) at 21:00. Nobody holds a claim on either file. The copy used the committed clips file; this touches animation tracks only, not the drawings.
- Incidents during the lane: the replica daemon set the catalog files and three lane scripts back to older versions until 18:13 (see `📝️sonnet-replica-revert.md`); the capacity gate could not admit 1500 MB, so every proof ran in 700 MB steps.

## Second pass: polish (same day)

Asked for: close the honey-locust 1:500 front islands, and fix what is still visible of the four section 3 plants. I rendered the live files first; all four plant items were still visible.

| Asset | What was visible | What changed | Live proofs |
| --- | --- | --- | --- |
| honey-locust | see-through islands inside the 1:500 foliage in front and elevation | four 1:500 masses thickened by 0.1 to 0.3 m (`m-main-1-a`, `m-main-3-a`, `m-riser-2-a`, `m-riser-4-a`; found with `search.py`, written in `apply.py` as `grow`); box unchanged | check `✓`, measure 16 of 16 PASS in every pose, VALID |
| hawthorn | 1:500 side elevation: one opening in the middle, one beside it, inner rings in two limb outlines | four masses (`s2-14`, `s4-6`, `s2-16`, `s2-3`) stretched sideways by 0.12 to 0.55 m, the four limb outlines redrawn from the body (`hawthorn.py`, then `flatten.ts`), one decision added (en, de) | check `✓`, guard `✓`, VALID |
| common-ash | 1:200 and 1:500 plan: limbs and twigs painted on top of the crown of other limbs | paint order only: all wood outlines before all crown outlines (`order.py`, 114 `z` values) | check `✓`, guard `✓`, VALID |
| stone-pine | 1:500 elevation and front: limbs painted over the needle plates | paint order only: the plates take their 1:200 order, far plates behind the near limbs, near plates in front (`order.py`, 23 `z` values) | check `✓`, guard `✓`, VALID |
| rowan | 1:500 was ten bounding ellipsoids, stacked ovals beside the lobed 1:200 crown | crown typified from 1:200 with `typify.ts` of the plant ticket (61 masses to 39), bound to the leader and decisions written by hand (`rowan.py`), outlines written as paths (`flatten.ts`) | check `✓`, guard `✓`, VALID |

"Guard" is `guard.ts` of the plant ticket: silhouette guard in the default pose with 0 failing rows at IoU 0.92, three-views guard with 0 findings. "VALID" is `r3-validate.ts --volumes`: schema 0, validateAsset 0, checkVolumes 0. Every live file equals its `landing/` copy.

### Measure in every pose: not PASS for the four plants, and not worse

The four plants are drawn with paths, like every hand-drawn plant; the catalog guard gates them in the default pose only (see `📝️fable-plants-components.md`). Rows of `guard.ts --every-pose`, before and after:

| Plant | Rows | Failing before | Failing after | Default-pose rows failing |
| --- | --- | --- | --- | --- |
| hawthorn | 24 | 14 | 14 | 0 |
| common-ash | 24 | 14 | 14 | 0 |
| stone-pine | 16 | 12 | 12 | 0 |
| rowan | 20 | 8 | 8 | 0 |

Making them pass in every pose means drawing their crowns as `body` shapes carried by their limbs, as done for fig-tree and honey-locust. That is a re-authoring of all path-drawn vegetation and was not part of this pass.

### Findings on the way

- Hawthorn plan: the note says the finer scales do not have the four plan openings. They do: the plan of 1:200 and 1:100 has openings around the top mass (0.51 m2 the largest at 1:200). A first candidate that closed them at 1:500 failed `volumes-cross-scale` (boundary distance p95 712.5 mm against 543.8 mm), so the 1:500 plan stays as the finer scales have it. Closing the plan means widening the top mass at all four scales.
- `close.ts` of the plant ticket, begun for the hawthorn, does not run: it stops with "s4-20 is no valid polyhedron after widening". I did not repair it; the hawthorn is closed by `hawthorn.py`.
- Rowan: the first typified candidate failed `volumes-connected` (masses on foliage bones, no limb wood at 1:500). Binding the masses to the leader, as the old 1:500 crown was bound, cured it.
- Common ash: `hidden.py` measures 340 of 357 m of wood under a crown mass at 1:500, 59 m of it painted on top before; 15 m of twig tips that lie above every mass are now hidden in the plan too. 1:100 has the same order defect (32 m) and was left: it draws leaf strokes between the outlines.
- In dark-line drawings an inner ring of one limb outline looks the same as a real opening; `hawthorn.py` prints both.

### Drawings looked at (second pass)

Before (live) and after, 1:500 unless noted: honey-locust front, elevation, storm elevation; hawthorn elevation, front, plan; common-ash plan at 1:500 and 1:200; stone-pine elevation and front; rowan elevation, front, plan, gale elevation.
- Honey-locust: front islands gone; in the elevation two or three specks of about 0.01 m2 remain, and one notch beside the leader that 1:200 has as well.
- Hawthorn: the middle of the elevation is closed; a small mark at the stem fork remains.
- Common ash: no limb lines on top of the crown; limbs show only through real openings between masses.
- Stone pine: limbs end at the near plates and pass behind them.
- Rowan: lobed crown with the corymbs, the same tree as 1:200.

### Files (second pass)

Changed in the catalog (`C/🌳️vegetation/<id>/🔣️.json`): `honey-locust`, `hawthorn`, `common-ash`, `stone-pine`, `rowan`.

New or changed in `T/🧰️fable-trees/`: `apply.py` (grow), `plan.py` (elevation and front), `search.py`, `gaps.py`, `hidden.py`, `order.py`, `hawthorn.py`, `rowan.py`, `plant.sh`, `land.sh`, `stage.sh`, `render.sh`, and `before/` and `landing/` copies of the four plants.

### Left open after the second pass

- Hawthorn plan openings around the top mass at every scale.
- Common ash 1:100 plan paint order.
- Every-pose rows of the path-drawn plants (table above).
- Suites `🧪️tests/🧊️catalog-silhouette` and three-views were not run as suites; `guard.ts` measures the same two guards per asset.
- The renders still went through a scratch copy of the staffage modules with the committed clips file; the live volume and clips modules still disagreed at 21:15.
- All proofs ran under 700 MB grants; requests of 1200 MB and more were not admitted.
