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

- Plants list section 3 of open-modelling-nature was not started: hawthorn 1:500 gaps, common-ash twigs outside the crown in plan, stone-pine 1:500 limbs over pads, rowan 1:500 coarser than 1:200. These are polyhedron and loft models and need their own pass.
- Honey-locust 1:500 front and storm elevation still show two or three small see-through islands inside the crown outline, and the top mass sits on about 0.5 m of visible leader. Both follow the 1:200 body, which the cross-scale rule holds the 1:500 body to.
- The catalog suite `🧪️tests/🧊️catalog-silhouette` and the three-views guard were not run as suites; only the two assets were measured.
- The renders were made through a scratch copy of the staffage modules, because the live export CLI did not load at that time: `🔨️modules/🧊️volume/🟦️.ts` imported `colourChannel` and `nodeChannels`, which `🎞️clips/🟦️.ts` no longer exports, and the importer flipped between a new and an old version (46840 and 41304 bytes) at 21:00. Nobody holds a claim on either file. The copy used the committed clips file; this touches animation tracks only, not the drawings.
- Incidents during the lane: the replica daemon set the catalog files and three lane scripts back to older versions until 18:13 (see `📝️sonnet-replica-revert.md`); the capacity gate could not admit 1500 MB, so every proof ran in 700 MB steps.
