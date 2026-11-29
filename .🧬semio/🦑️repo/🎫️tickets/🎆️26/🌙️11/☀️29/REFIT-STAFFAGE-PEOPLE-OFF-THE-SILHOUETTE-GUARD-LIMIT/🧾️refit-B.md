# 🧾️ Lane REFIT-B: 17 People Refitted to Their Solids

INTERIM (2026-11-29 14:40), work in progress: the method, the tools and the state of the queue are final, the per-person numbers are filled in as each person lands. The last section says what is landed and what is not.

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `K` = this ticket folder, `FB` = `K/🧰️refit-B` (tools and recipes, kept), `GEN` = `K/🗑️generated/B` (deleted at the close), `F` = `26/11/14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/🧰️finish`, `U` = `26/11/22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS`. No test, budget, threshold, rule, engine, schema or writer file was touched; every measuring run went through `repo capacity run` (`FB/q.sh`), at most two requests at a time.

## 1. Measured Before

All 17 people measured on 2026-11-29 11:05 to 11:30 (`FB/guard.sh`, `FB/look.sh`; `F/margins.py`): 85 checks of 17 people above 75 % of their limit, 66 of them distance checks.

| Person | Distance checks above 75 % | Which |
| --- | --- | --- |
| `pregnant-person` | 4 | 1:50 front 13.3 mm of 15 (89%); 1:50 plan 13.7 mm of 15 (91%); 1:100 elevation 22.8 mm of 30 (76%); 1:100 front 30.0 mm of 30 (100%) |
| `presenter-at-flipchart` | 4 | 1:50 elevation 15.0 mm of 15 (100%); 1:50 front 13.1 mm of 15 (87%); 1:50 plan 14.6 mm of 15 (97%); 1:100 front 28.6 mm of 30 (95%) |
| `schoolchild-with-backpack` | 3 | 1:50 front 15.0 mm of 15 (100%); 1:50 plan 15.0 mm of 15 (100%); 1:100 elevation 22.8 mm of 30 (76%) |
| `seated-office-worker` | 3 | 1:50 elevation 13.3 mm of 15 (89%); 1:50 front 11.9 mm of 15 (79%); 1:100 front 30.0 mm of 30 (100%) |
| `sleeping-person` | 3 | 1:50 elevation 15.0 mm of 15 (100%); 1:50 front 12.6 mm of 15 (84%); 1:100 elevation 23.7 mm of 30 (79%) |
| `standing-phone-user` | 4 | 1:50 elevation 14.6 mm of 15 (97%); 1:50 front 13.3 mm of 15 (89%); 1:50 plan 12.6 mm of 15 (84%); 1:100 front 30.0 mm of 30 (100%) |
| `sunbather-on-towel` | 3 | 1:50 front 15.0 mm of 15 (100%); 1:100 elevation 23.7 mm of 30 (79%); 1:100 front 25.6 mm of 30 (85%) |
| `surveyor-with-total-station` | 5 | 1:50 elevation 15.0 mm of 15 (100%); 1:50 front 13.1 mm of 15 (87%); 1:50 plan 13.5 mm of 15 (90%); 1:100 elevation 26.5 mm of 30 (88%); 1:100 front 23.7 mm of 30 (79%) |
| `teenager-with-headphones` | 3 | 1:50 elevation 14.6 mm of 15 (97%); 1:50 front 13.3 mm of 15 (89%); 1:100 front 30.0 mm of 30 (100%) |
| `tennis-player` | 4 | 1:50 elevation 15.0 mm of 15 (100%); 1:50 front 13.1 mm of 15 (87%); 1:100 front 28.6 mm of 30 (95%); 1:100 plan 24.8 mm of 30 (83%) |
| `tour-guide` | 5 | 1:50 elevation 11.9 mm of 15 (79%); 1:50 front 12.0 mm of 15 (80%); 1:100 elevation 30.0 mm of 30 (100%); 1:100 front 29.3 mm of 30 (98%); 1:100 plan 29.3 mm of 30 (98%) |
| `traveller-with-rolling-suitcase` | 4 | 1:50 elevation 14.6 mm of 15 (97%); 1:50 front 15.0 mm of 15 (100%); 1:50 plan 14.6 mm of 15 (97%); 1:100 plan 22.8 mm of 30 (76%) |
| `waiter-with-tray` | 6 | 1:50 elevation 13.7 mm of 15 (91%); 1:50 front 15.0 mm of 15 (100%); 1:50 plan 15.0 mm of 15 (100%); 1:100 front 30.0 mm of 30 (100%); 1:100 plan 23.4 mm of 30 (78%); 1:200 elevation 47.2 mm of 60 (79%) |
| `walking-commuter` | 2 | 1:50 front 15.0 mm of 15 (100%); 1:50 plan 11.9 mm of 15 (79%) |
| `waving-person` | 4 | 1:50 elevation 12.6 mm of 15 (84%); 1:50 front 15.0 mm of 15 (100%); 1:100 elevation 26.5 mm of 30 (88%); 1:100 front 30.0 mm of 30 (100%) |
| `worker-with-jackhammer` | 6 | 1:50 elevation 14.3 mm of 15 (95%); 1:50 front 15.0 mm of 15 (100%); 1:50 plan 15.0 mm of 15 (100%); 1:100 elevation 26.3 mm of 30 (88%); 1:100 plan 25.9 mm of 30 (86%); 1:200 elevation 50.9 mm of 60 (85%) |
| `worker-with-pallet-jack` | 3 | 1:50 front 15.0 mm of 15 (100%); 1:50 plan 15.0 mm of 15 (100%); 1:200 elevation 50.3 mm of 60 (84%) |

## 2. Method

The cure of `wheelchair-user` (a drawn shape redrawn from the lengths of its solid) is repeated per located shape, with one rule that the first landing taught: **a located shape is redrawn as its body solid itself, the same solid in the three views.**

- Located: `FB/look.ts` (the guard's own `measureAsset`, then the clusters of `F/where.ts` above 60 % of the limit with the drawn shapes and the solids next to each, and pictures), `FB/cover.ts` (which solids a drawn shape stands for: the solids it holds to 70 %, and the orphans it holds to 30 % that no other shape holds), `F/at.ts` through `FB/ask.sh`.
- Redrawn (`FB/kit.ts`, applied by `FB/refit.ts` from the recipe `FB/people/<id>.json`): a loft of the body as the `loft` shape of the same sections (the schema's "one definition for the loft shape of a drawing and the loft solid of a volume"); a round capsule and an ellipsoid as lofts on their axis (8 and 7 sections); a box square to its bone and an extrusion as the `extruded` prism of the same profile; a straight slender box (an easel leg) as the loft of its tube. A shape that stood for several solids (a hand for palm, heels and fingers; a shoe for upper and sole) becomes its main solid and every other solid a shape of its own directly under it. A solid that no shape drew (a sock at 1:100, a toe box in front and plan) is added.
- Strokes: a hem or sole line that ran out over the edge of the body is shortened to end on it (`FB/trim.ts`); a line whose pen width covered a gap the body has is left out.
- `sleeping-person`: the quilt baffles the clusters name are redrawn as skinned lofts through nine cuts of their mound (`FB/baffles.py`, the way of `U/🧰️matrix/MH-5/quilt.py`), instead of the prism up to the highest point of the mound.
- The rounds (`FB/round.sh`: trial copy, look, cover, merge by `FB/auto.py`) ran inside one grant per batch; what no rule covers is printed for the hand and was decided by hand in the recipe.

**What the first landing taught.** The first recipes redrew a merged shape as the exact outline of its solids in the one view that was tight (`U/🧰️silhouette/R2-HB/outline.ts`, a prism on the bone). Guard, `validateAsset`, sweep and check CLI were clean, but the multiview gate and the official scan found hard findings in other poses (`pregnant-person`: bone `hand-r` elevation against plan 39 mm in `cradling-belly`; `presenter-at-flipchart`: bone `hand-l` elevation against front 71 mm in `writing`): an outline of one view is a different body in the other two. Both catalog files were restored from their backup within three minutes (digests checked), the outlines were replaced by the solids themselves, and the multiview gate on the trial copy became a precondition of every write (`FB/final.sh`).

**Two things about the guard that decide a refit** (read in `🌓️silhouette/🟦️.ts`, nothing changed there):

- A `slender` solid is compared as a stroke of the drawn width whose ends are extended by half that width (`strokeQuad`). A 30 mm tube drawn at its true length therefore measures exactly 15.0 mm at both ends, by construction. Only a filled `loft` shape on the bone of the solid makes the guard compare the true solid (`drawsBody`); that is why tubes, rods and straps are drawn as lofts here.
- The masks are sampled at cell centres and only the volume mask is sealed, and only for hairlines below a quarter cell. A gap of 1 to 3 mm that the body really has (hair to collar of `pregnant-person`) is resolved or not with the position of the raster, which moves with every change of the bounds. A drawing that fills such a gap passes or fails by raster luck; drawn as the solids themselves, both masks agree wherever the raster lies.

## 3. Results per Person

RESULTS

## 4. Not Reached, With the Reason

NOT_REACHED

## 5. Tools and Files

Catalog files changed (repo-relative): CATALOG_FILES

Tools in `FB`, all kept: `env.sh`, `q.sh`, `run.sh`, `seq.sh` (queue and chains); `guard.sh`, `look.ts`, `look.sh`, `where.sh`, `brief.py`, `plan.py`, `cover.ts`, `cover.sh`, `draft.py`, `bones.py`, `show.py`, `ask.sh`, `table.py` (measuring and locating); `kit.ts`, `refit.ts`, `auto.py`, `round.sh`, `baffles.py`, `trim.ts`, `trim.sh`, `outline.sh`, `notes.py`, `notes.sh`, `note.py`, `glossary.json`, `people/<id>.json` (the refit); `light.sh`, `final.sh`, `prove.sh`, `long.sh` (the proof chain).

Queue: the host had 4.0 to 5.6 GB available with 8 to 13 requests waiting all day; a request of this lane waited 10 minutes at 11:00 and 25 to 55 minutes from 12:20 on. Measured peaks: look of one person 680 MB, write with gate, scan, guard and check CLI 700 MB, matrix 590 MB.
