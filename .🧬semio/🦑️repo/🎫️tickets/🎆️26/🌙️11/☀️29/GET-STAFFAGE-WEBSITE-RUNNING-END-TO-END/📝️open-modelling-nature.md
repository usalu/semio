# Open Modelling, Work Order for Fable (state 2026-12-13)

Nothing below was changed by the execution agent. Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `C` = `S/🗂️catalog`. Tolerance of the balance check: |force residual| at most max(1e-6 N, total weight x 1e-6) = total mass x 9.80665 x 1e-6, a few millinewtons for a person. Source of the numbers: the lane's scans (`REFIT-.../🗑️generated/gaits/scan/*.txt`, `🧾️gaits-and-motion-sampling.md`, fine grid = 9 times plus every key, contact, phase and event time and the midpoints between them); these assets were not written since. "Measured" is the horizontal residual in N (the vertical one is 0 at each time); the check reports it as `force residual fx, fy N`.

## 1. Clips that exceed the tolerance with the finer balance sampling

Total of 18 clips in 17 assets. With the stricter check (`balanceInstants`) all of them are red in the check CLI. Rows marked "9 times" are red at the evenly spaced 9 times already, so the check CLI is red for them today.

| Asset | Clip | Time (s) | Measured (N) | Tolerance (N) | Cause given by the lane report |
| --- | --- | --- | --- | --- | --- |
| worker-carrying-box | carry-walk | 0.055 | 820.0 | 0.00102 | ten posed keys 0.11 s apart, feet disagree in double support (as the stroller had); needs its own keyer with the arms on the box |
| | | 0.110 | -33257.8 and 6999.5 (two contact states) | | |
| | | 0.605 | -276.2 | | |
| | | 0.0688 / 0.6188 (17 times) | 856.7 / -841.2 | | |
| worker-carrying-box | set-down | 0.000 (9 times) | -408.3 | 0.00102 | starts from rest at the full acceleration of the squat; needs a first key that eases in |
| person-pushing-bicycle | push-walk | 0.090 and each stride +0.9 s (21 strides) | -11397.3 | 0.00092 | stroller's cause, 21 strides in 18.9 s; needs its own keyer |
| | | 0.045 and each stride +0.9 s | 163.7 | | |
| e-scooter-rider | kick-start | 3.200 (last time, 9 times) | 47156.9 | 0.00087 | the glide ends with a speed step in the last 25 ms |
| | | 3.175 / 3.1875 | -9613.0 / 11135.2 | | |
| | | 1.1875, 1.975, 2.025 | -107.9, -316.7, -330.7 | | kick |
| used-fridge-freezer | carry | 5.906 | below 0.05 (above the tolerance) | 0.00082 | solve of the tilted hand truck, not motion: look at the precision of the solver |
| used-classical-guitar | carry | 10.050 | -48.7 | 0.0000446 | eases `in`, `out`, `step` meet |
| dancer | plies-and-rises | 2.200 / 3.800 | -20.2 / -4.6 | 0.00071 | |
| elderly-with-cane | cane-gait | 1.088 | -4282.0 | 0.00072 | cane tip and left ball leave at the same instant |
| hiker-with-trekking-poles | uphill-walk | 0.5367, 1.2267 | -124.2 | 0.00090 | |
| | | 0.575, 1.265 | -314.7 | | |
| | | 0.138, 0.828 | 13.7, 12.3 | | |
| person-in-winter-coat | stamp-feet | 0.05, 1.25 | -2109.2 | 0.00075 | boot lifted with ease `out`, set down with ease `in`: starts and lands at full speed |
| | | 0.65, 1.85 | -3198.5 | | |
| courier-with-hand-truck | push-walk | 0.120 / 0.720 | 23.5 / 20.7 | 0.00131 | |
| jogger | stretch | 1.6909 / 1.700 / 1.800 / 7.8485 | 306.3 / 854.3 / -165.4 / 91.4 | 0.00071 | |
| leaning-person | push-off | 1.400 / 1.4025 / 1.455 | -376.5 / -558.7 / -114.4 | 0.00065 | |
| | | 2.395 / 2.3975 / 2.400 | 122.4 / 455.0 / 52.4 | | |
| person-hanging-laundry | hang-shirt | 5.600 | -8.9 | 0.00081 | |
| person-stretching | stretch-routine | 0.15, 6.85 | 126.8 | 0.00058 | `linear` meets `smooth` |
| | | 13.15, 18.85 | -2062.5 | | |
| traveller-with-rolling-suitcase | pull-walk | 0.361 / 0.961 | 225.6 | 0.00083 | the commuter's walk with the trolley on the arm; the pelvis path moves the trolley |
| | | 0.4375 / 1.0375 | 174.0 | | |
| | | 0.372 / 0.972 | -24.2 | | |
| worker-with-pallet-jack | pull-walk | 0.120 / 0.720 | 20.5 / -11.4 | 0.00494 | |
| city-bicycle | brake-and-park | 3.480 / 4.200 | 217.6 / -49.6 | 0.00019 | stand touches down, rear wheel leaves |
| motor-scooter | stop-and-shut-down | 4.590 / 5.200 | 2085.8 / -66.0 | 0.00127 | same pattern as the bicycle |

All 17 assets of the table were run through the landed check CLI (`--asset <id>`, 1500 MB): every time and residual above was reproduced (to the three digits the CLI prints); `person-in-winter-coat` is red only in `stamp-feet` (its walk was fixed); the CLI prints at most 28 problems, so `person-pushing-bicycle` shows 14 of its 21 strides (to 11.79 s; the scan counts 42 times over 21 strides). The table therefore holds measured results of the landed check only, apart from the vertical residual (0 everywhere) and the fridge row (clean in the CLI, see section 4). The exact lines are written by the check CLI itself (`repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id>`); rerun it per asset after a change.

## 2. Silhouette lane (default pose `calm`)

Whole-asset validation, check CLI, three-views guard (0 findings), renders: all clean for fig-tree and honey-locust at the files of 23:18 and 23:26 (see `📝️fable-limit-inventory.md`). Open:

- fig-tree, measure gate 1 (`BBOX`, body box within one feature of `dimensions` 7.59 x 5.706 x 7.426 m, default pose): 1:500 box 7.7173 x 5.7591 x 7.4882 m (width +0.127 m, limit 0.075); 1:100 7.5110 x 5.6845 x 7.2925 (-0.079, -0.0215, -0.1335, limit 0.015); 1:50 7.4706 x 5.6763 x 7.4372 (-0.119, -0.030, +0.011, limit 0.0075). The drawing edits of the rounds only touched `representations/*/geometry`, so the volumes (the box) are as before.
- Does the `BBOX` flag fail the real suite? `🧪️tests/🧊️catalog-silhouette`, scenario `asset-agreement` (level long, loops over the whole catalog, no filter for single assets), asserts for each authored scale in the default pose that the body box is within one smallest feature of `dimensions` (`assert.ok(b.ok, ...)`), and then IoU and Hausdorff. `ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts` is that loop restricted to named assets (same `measureAsset`, same box test, same row gates); run on the final files it says: **fig-tree FAIL (BBOX at 1:500, 1:100, 1:50), honey-locust FAIL (BBOX at 1:500, 1:100, 1:50), dairy-cow PASS in every pose and scale** (`measure-dairy-cow-4.log`, bbox `ok`, 1:50 elevation 0.0101 against 0.015). So the two trees would fail `asset-agreement` at its first assertion, before the IoU and distance rows (which pass). The failure is old: the `volumes` and `dimensions` of both files equal those of the commit of 2026-12-09 byte for byte (only `representations` differ). The suite itself was not run here (it loads all 152 assets and cannot be restricted to two without changing it).
- fig-tree, non-default pose `storm` 1:500 elevation: distance 0.3861 m against 0.15 m, IoU 0.873 (the catalog guard scans the default pose only).
- honey-locust, measure gate 1 (dimensions 11.146 x 15 x 12.315 m): 1:500 12.4919 deep (+0.177 m, limit 0.075); 1:100 11.0727 x 14.9527 x 12.1920 (-0.073, -0.047, -0.123, limit 0.015); 1:50 11.0356 x 15.0033 x 12.2600 (-0.110, +0.003, -0.055, limit 0.0075).
- honey-locust, non-default poses with a failing row (`windy`, `storm`, `autumn-gold`, scales 1:500 to 1:50): ten rows `FAIL`, see `🗑️generated/fable-silhouette/measure-honey-locust-5.log`.
- Seen in the renders: honey-locust 1:500 plan shows two small see-through diamonds near the centre of the crown; honey-locust 1:50 front carries the top foliage mass on a bare stalk about 4 m long; dairy-cow 1:50 elevation has serrated edges on the dark patches and a ring around the front view of the head (as authored, nothing failing).

## 3. Plants

- hawthorn 1:500: the crown of 26 masses leaves a small see-through gap in the middle of the elevation and four in the plan that the finer scales do not have; within the cross-scale tolerance (375 mm), no rule fails. `🧰️scripts/volume-cure/close.ts` (STAFFAGE-PLANT-COLLECTION-WAVE) was begun for it and never run.
- common-ash 1:200 and 1:500 plan: a few carried twigs show beyond the crown outline on one side; hiding them in the plan is not written.
- stone-pine 1:500 elevation: limbs painted over the pads; rowan 1:500 coarser than 1:200; decision texts say "0 crown masses" and "1 crown masses" in every typified plant (`P/📝️volume-cure-final.md`).

## 4. used-fridge-freezer `carry`, 5.906 s: the cause is not solver conditioning

Probe `solveStructure` of the clip at 5.8 to 6.0 s (execution, nothing changed):

| time (s) | residual fx (N) | active supports | note |
| --- | --- | --- | --- |
| 5.800 | 7e-15 | all 6 contacts, 2 grips | balanced |
| 5.906 | 0.0121 | carton-corner-rl lifted | `carton-corner-rr` carries 1.966 N normal and a tangential force of 0.983 N = 0.5 x 1.966 N: friction at its cap (mu 0.5) |
| 5.910 | **6.151** | rr, rl and grip-l lifted | larger than at 5.906 and in no grid of the check |
| 5.950 | 9e-29 | corners and wheels with 0 N | balanced |

So the residual belongs to the lift-off of the carton corners and of the left grip between 5.5 s (`tilted-key`, ease `out`) and 7 s (`carried`, `smooth`): a contact reaches its friction cap, then drops out within milliseconds; the fault is a motion/contact-schedule one, and it is larger (6.15 N) a few milliseconds later than the time the report named. No tolerance was touched, no solver change was made. Needs a look at the clip between 5.5 and 7 s (contact spans of the corners and grips end at 7 s while the carton leaves them earlier), or a solver study of the sequence of lift-offs with the contact set of 5.91 s; it stays on the list. The check CLI passes the asset today because its instants (9 evenly spaced times, keys, midpoints) do not hit 5.91 s.

## 5. Which open item fails what today

Verified by run of the check CLI on the live tree after the stricter check landed: all 17 assets of section 1 red at the times of the table; `parent-with-stroller` and `used-fridge-freezer` clean.

| Item | Fails today | What fails |
| --- | --- | --- |
| Section 1, 16 assets / 17 clips other than the fridge | check CLI (`--asset <id>`) | force residual at the listed times (set-down and kick-start also before the stricter check) |
| used-fridge-freezer carry | nothing | only a finer grid than the check's (5.91 s, 6.15 N) |
| fig-tree and honey-locust, `BBOX` rows of section 2 | the catalog silhouette guard (`🧪️tests/🧊️catalog-silhouette`: its first gate is the same box test); not run as a suite here | body box against `dimensions` |
| fig-tree storm 1:500, honey-locust windy/storm/autumn-gold rows | not the catalog guard (default pose only); `measure.ts --poses` shows FAIL | distance or IoU in a non-default pose |
| honey-locust diamonds, floating top mass, dairy-cow serrated patches | nothing | looks only |
| hawthorn 1:500 gap, common-ash twigs, stone-pine, rowan, coarser 1:500 | nothing (within the cross-scale tolerance) | looks only |
| "0 crown masses" / "1 crown masses" texts | nothing | wording only, see section 6 |

## 6. Plural texts of the typified plants (done)

Corrected by hand in place, English and German, in 10 assets: black-alder, common-ash, european-beech, european-larch, horse-chestnut, norway-maple, norway-spruce, sycamore-maple, field-maple, hawthorn (the first eight carry the "0/1 crown masses" sentences, field-maple and hawthorn only "1 times"/"1-mal"). Text only, no number changed: a sentence about something that does not occur is left out ("Omitted: surface roots, ...", "stay where they are, none of them left out or merged, each faceted anew ..."; German "bleiben an ihrem Ort, keine entfällt oder wird zusammengefasst, jede neu facettiert ..."); one is singular ("1 crown mass that rises at most 75 mm out of its neighbours", "1 that rises ... is left out", "once two neighbours ... became that envelope", "once a mass that then hung free ..."; German "1 Kronenmasse, die ... ragt", "einmal wurden zwei Nachbarn ... zu dieser Hülle", "einmal ist eine Masse ..."). The edit was made by a throwaway program kept in the session scratchpad (not in the repo; `singular-texts.py` was deleted unapplied), with every sentence form written out by hand and every file's modification time checked unchanged between read and write; the files were last written before the hold on catalog changes. Still plural, not in the order: "1 transpiration outlets", "1 Transpirationsauslässe" and similar. The ids went to the model-catalog lane through the coordinator. Proof per asset: schema and `validateAsset` (`r3-validate.ts --catalog-only`) and the check CLI; see the inventory for the results.
