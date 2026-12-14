# Lane `fable-balance-b2`: the open items of `fable-balance-b`

State 2026-12-13 night. Both open items of `📝️fable-balance-b.md` are done on the live catalog. No rule, tolerance or test was touched.

Paths: `T` = this ticket folder, `K` = `T/🧰️fable-balance-b2` (tools, kept), `D` = `…/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D` (the refit lane; its op lists are in `D/ops`), `C` = `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans`.

## Result

| Person | File before → now (sha-256, 16) | What changed in this lane | Proof chain on the file of now | Check CLI |
| --- | --- | --- | --- | --- |
| traveller-with-rolling-suitcase | `b32d61abd12f13ce` → `76aa82b3617071b0` | arm and case of `pull-walk`, seven poses, three drawn shapes at 1:100, two texts | 9 of 9 | ✓ |
| dancer | `59f4e90346cbc588` → `b99aff9285402c3c` | 20 loft ops and 2 notes at 1:50 and 1:100 (new `D/ops/dancer.json`) | 9 of 9 | ✓ |
| person-hanging-laundry | `737980b5d25e625e` (unchanged) | nothing, proof only | 9 of 9 | ✓ |
| worker-with-pallet-jack | `468c817217f223cd` (unchanged) | nothing, proof only | 9 of 9 | ✓ |
| courier-with-hand-truck | `b5edd6f6db3fc4db` (unchanged) | nothing, proof only | 9 of 9 | ✓ |

The proof chain is `D/prove.sh`, the one the other four people of lane `fable-balance-b` have: gate over every subject (0 hard findings), official scan (clean), silhouette guard (OK), `validateAsset` (0 issues), three-views sweep (0 findings), largest share of a distance limit (at most 75 %), check CLI (✓), matrix of the asset (0 fail), file unchanged at the end.

## 1. Traveller: the pulling arm

### What was wrong

The pulling arm was keyed almost straight (elbow 8°) and in line with the case. The hand therefore could not give, the case followed every rise and fall of the pelvis, and its wheels ran at 0.69 to 1.35 m/s under a walk of 1.02 m/s.

### What it is now

- The case rolls level: constant tilt of 38° (the tilt of `ready-to-walk`, so `tilt-and-go` hands over without a jump of the tilt), wheel patch on the ground at a steady 1.02 m/s, 0.745 m behind the start of the pelvis. The two sliding joints of the case take the pelvis path out at every key.
- The left arm takes the difference: the elbow bends between 26° and 49° over a step, the upper arm swings between 24° and 37° behind the trunk, the wrist is straight. Shoulder and elbow are solved at each of the 49 keys so that the grip is on the handle.
- The wheels turn evenly, exactly five turns per cycle.
- The six key poses of the walk and `pulling-suitcase` have the same arm and case at their time of the cycle, each solved on the legs of that pose (wheel on the ground and hand on the handle within 4 µm).
- Texts (en and de): the clip says what the arms do now, and no longer that the right arm swings (it holds the bag strap and has no keys). `pulling-suitcase` said 1.2 m/s and "about 45 degrees"; it says 1.0 m/s (3.7 km/h) and 38 degrees.
- Drawing at 1:100: left sleeve, forearm and wrist are now the lofts of their solids in all three views (three ops appended to `D/ops/traveller-with-rolling-suitcase.json`, with a note in the decisions). Without them the bent elbow pushed the plan of `pulling-suitcase` at 1:100 to 30.2 mm against a limit of 30.0 mm, a row that passed before. The right sleeve was already drawn this way.

Legs, trunk, bag, right arm, `ready-to-walk`, `tilt-and-go` and the default pose are untouched.

### Before and after

| Measure of `pull-walk` | Before | Now |
| --- | --- | --- |
| Elbow (`forearm-l`) | 7.9° to 8.1° | 26.4° to 49.4° (limit 0° to 150°) |
| Upper arm (`arm-l`) | −18.1° to −17.9° | −36.6° to −24.1° (limit −60° to 170°) |
| Tilt of the case | −42.5° to −38.3° | −38.0° constant |
| Wheel speed along | 0.689 to 1.346 m/s | 0.989 to 1.033 m/s |
| Wheel patch over the ground | −0.07 to 0.10 mm | −0.07 to 0.10 mm |
| Hand to handle at the keys | 0 | 0 |
| Hand to handle, evaluated clip | up to 9.59 mm | up to 8.38 mm |
| Grids 9 / fine / near / 481 above tolerance | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| Largest horizontal inertia over normal force | 0.510 at 0 s | 0.501 at 0 s |
| Left heel to the shell of the case, least | 147 mm | 110 mm |
| Joints outside their limits | none | none |

| Silhouette | Before | Now |
| --- | --- | --- |
| Guard, largest share per scale (1:50 / 1:100 / 1:200 / 1:500) | 75.0 / 75.0 / 59.9 / 23.9 % | 75.0 / 75.0 / 59.9 / 23.9 % |
| Guard distance 1:100 plan, default pose | 18.8 mm | 13.5 mm |
| `measure.ts --poses`, 16 rows | 11 pass, 5 fail | 13 pass, 3 fail |
| Gate, scan, `validateAsset`, sweep | clean | clean |
| Matrix, 252 cells | 105 ok, 42 range-end, 105 group-drift, 0 fail | 105 ok, 42 range-end, 105 group-drift, 0 fail |

Pose rows that changed (IoU / largest distance in mm per view):

| Row | Before | Now |
| --- | --- | --- |
| 1:100 `standing-with-suitcase` | fail, plan 0.976 / 51.6 | pass, plan 0.992 / 14.3 |
| 1:100 `tilting-suitcase` | fail, plan 0.973 / 44.0 | pass, plan 0.984 / 14.4 |
| 1:100 `pulling-suitcase` | pass, plan 0.963 / 27.0 | pass, plan 0.968 / 21.9 |
| 1:200 `pulling-suitcase` | pass, elevation 7.1, plan 30.3 | pass, elevation 16.0, plan 25.2 |
| 1:500 `pulling-suitcase` | pass, plan 31.0 | pass, plan 38.0 |
| 1:50 `pulling-suitcase` | fail, elevation 41.6, front 17.3, plan 20.3 | fail, elevation 41.6, front 17.3, plan 21.9 |

The three rows that still fail (1:50 `pulling-suitcase`, `standing-with-suitcase`, `tilting-suitcase`) failed before this lane; the two others do not involve the arm.

### What to know

- **The balance ratio barely moved** (0.510 → 0.501). It is set by the body at the heel strike, not by the 8.75 kg case; a steady case removes its share only.
- **The hand still leaves the handle by up to 8.4 mm between keys.** The earlier report guessed breathing; that is confirmed. The evaluation adds the breathing of the chest to every clip (`withRespiration`: torso 0.5° and 3 mm at 20 breaths per minute), a 3 s cycle on a 1.2 s walk, so no key can cancel it. In the keyed skeleton the gap is below 5 µm.
- **The case is 0.1 m closer to the walker** (wheel 0.745 m behind instead of 0.80 to 0.85 m), because a bent arm is shorter. The trailing left heel passes the shell at 110 mm (`K/clearance.ts`).
- **The elbow works 23° per step.** That is what a level case costs under a pelvis that rises 39 mm. A straighter arm makes it work more, not less; 0.745 m was chosen between elbow range and heel clearance.

## 2. The four people with clip-only edits

Only one clip of each differs from the file before lane `fable-balance-b` (compared against `🧰️fable-balance-b/before`: of the top-level parts only `clips`, and there one clip).

### Shares of the guard's distance limit (largest of the three views, %)

| Person | Before, 1:50 / 1:100 / 1:200 / 1:500 | Now | Largest |
| --- | --- | --- | --- |
| dancer | 97.6 / 97.6 / 50.0 / 26.5 | 75.0 / 75.0 / 50.0 / 26.5 | 75.00 (was 97.63) |
| person-hanging-laundry | 70.7 / 75.0 / 72.5 / 36.0 | 70.7 / 75.0 / 72.5 / 36.0 | 75.00 |
| worker-with-pallet-jack | 75.0 / 63.7 / 37.5 / 16.3 | 75.0 / 63.7 / 37.5 / 16.3 | 75.00 |
| courier-with-hand-truck | 72.9 / 75.0 / 55.3 / 23.9 | 72.9 / 75.0 / 55.3 / 23.9 | 75.00 |

"Before" of the three unchanged people is the proof of 2026-12-12 on the file before the clip edit (`🧾️refit-final.md`); the drawing did not change, so the shares are the same to the digit.

### Proof chain

| Person | Gate | Scan | Guard / validate / sweep | Check | Matrix before the clip edit | Matrix now | `--poses` rows |
| --- | --- | --- | --- | --- | --- | --- | --- |
| dancer | 0 hard | clean | OK / 0 / 0 | ✓ | not proven before; on `59f4…` today: 14 ok, 238 group-drift, 0 fail | 14 ok, 238 group-drift, 0 fail | 6 pass, 14 fail (before 6 pass, 14 fail) |
| person-hanging-laundry | 0 hard | clean | OK / 0 / 0 | ✓ | 0 ok, 189 group-drift, 63 range-end, 0 fail | the same | 8 pass, 4 fail |
| worker-with-pallet-jack | 0 hard | clean | OK / 0 / 0 | ✓ | 168 ok, 84 group-drift, 0 fail | the same | 9 pass, 3 fail |
| courier-with-hand-truck | 0 hard | clean | OK / 0 / 0 | ✓ | 63 ok, 189 group-drift, 0 fail | 56 ok, 196 group-drift, 0 fail | 11 pass, 5 fail |

- **Courier: seven matrix cells moved from `ok` to `group-drift`** with the new `push-walk`. `group-drift` is the reported tier (a bone drawn in several shapes whose extent differs between two views at some instant); it is not a failure and no cell fails. I did not work on it.
- **`measure.ts --poses` fails rows in every one of these people, and did before.** It measures every non-key pose, the catalog gate only the default pose. The rows depend on poses and drawing, which the clip edits did not touch. Measured on the files before the clip edit (`K/final.sh`): hanging-laundry 8 pass and 4 fail, pallet-jack 9 and 3, courier 11 and 5, the counts of now. The three people of lane `fable-balance-b` that already had the refit ops fail rows too (jogger 5 of 24, leaning-person 6 of 20, person-stretching 5 of 20), so "the same standard" cannot mean zero failing rows; I held it to "no row worse than before".

Failing rows now (view that misses, largest distance in mm against the limit of two features):

| Person | Rows |
| --- | --- |
| person-hanging-laundry | 1:100 `shaking-out` (front 33.5 of 30), 1:100 `lifting-from-basket` (front 30.2, plan 67.1 of 30), 1:50 `shaking-out` (17.8 / 29.1 / 30.0 of 15), 1:50 `lifting-from-basket` (20.2 / 40.1 / 62.3 of 15) |
| worker-with-pallet-jack | 1:100 `pumping` (plan 48.8 of 30), 1:50 `pumping` (plan 50.5 of 15), 1:50 `parked` (plan 39.8 of 15) |
| courier-with-hand-truck | 1:500 `tilted-back` (plan IoU 0.917), 1:500 `parked-upright` (plan IoU 0.896), 1:100 `parked-upright` (plan 48.8 of 30), 1:50 `parked-upright` (20.6 / 26.2 / 20.6 of 15), 1:50 `walking-contact` (front 18.5, plan 23.5 of 15) |
| dancer | `releve-first` and `first-position` at all four scales, `passe-releve` and `preparation-fourth` at 1:50, 1:100 and 1:500 (largest: front 193.5 mm of 60 at 1:200 `first-position`, front 150.0 mm of 30 at 1:100 `preparation-fourth`) |

### Dancer: the refit ops

The dancer was never in the refit ticket and stood at 97.6 % of the limit. `D/ops/dancer.json` (new, 20 lofts and 2 notes; `refit.ts` applied once more to the live file changes nothing, 0 refused) draws these parts as the lofts of their body solids:

| Scale | View | Parts | Cluster it cured |
| --- | --- | --- | --- |
| 1:50 | elevation | both shoes with soles and toe soles, left shank, left upper arm, armband | 14.6 mm at the right toe, 13.7 and 11.4 mm at the left shoe, 13.3 mm at the left shank, 11.4 mm at the armband |
| 1:50 | front | headband, left shoulder, hair | 13.5 mm at the headband, 12.6 mm at the shoulder, 12.0 mm at the hair |
| 1:50 | all three | hair, top (`shirt`), hem, shorts | none in the default pose: see below |
| 1:100 | front, plan | right shoulder | 22.8 mm front, 29.3 mm plan |
| 1:100 | plan | left shoulder, right hand, top (`shirt-core`) | 24.0 and 23.7 mm; the top closes the notch the true shoulder opened (39.9 mm in the first trial) |

Hair, top, hem and shorts are in all three views because the gate demands that the views agree while the figure turns: with the true hair in the front view, the swept profiles of shorts and top in the plan reached 44 mm farther to the side than anything in the front view at 0.99 s of `pirouette` (hard finding `sync-lateral`, tolerance 41 mm); with those true in front and plan, the side view reached 42 mm farther (`sync-forward`). With all three views drawn from the same solids both are gone. `K/lateral.ts` names the shapes behind such a finding.

Default pose, largest distance in mm (IoU):

| Scale | View | Before | Now |
| --- | --- | --- | --- |
| 1:50 | elevation | 14.6 (0.952) | 11.3 (0.981) |
| 1:50 | front | 13.5 (0.981) | 9.4 (0.985) |
| 1:50 | plan | 11.3 (0.975) | 11.3 (0.976) |
| 1:100 | elevation | 21.9 (0.940) | 21.9 (0.940) |
| 1:100 | front | 22.8 (0.949) | 22.5 (0.953) |
| 1:100 | plan | 29.3 (0.941) | 21.9 (0.957) |

1:200 and 1:500 are untouched. The 14 failing pose rows of the dancer are the same 14 as before. In the ten rows at 1:50 and 1:100 every IoU rose or stayed (1:50 plan of `releve-first` 0.829 → 0.937, of `first-position` 0.818 → 0.937) and every largest distance fell or stayed, with one exception: 1:50 `preparation-fourth` elevation 26.8 → 27.7 mm, in a row that already failed at 131 mm in the front view.

## Capacity

Every run went through `repo capacity run` with 1200 MB or less (400 to 1200; the matrix peaked at 409 MB). The queue was long while the release build held 5.8 GB: two runs waited about 25 minutes and ended without a grant; they were repeated.

## Left open

- **`measure.ts --poses` rows that fail in non-default poses** (table above, and the three reference people). Curing them means drawing the limbs of those poses as lofts, as done here for the traveller's left arm at 1:100; it is a job per person and scale and was not in this lane.
- **Courier, seven more `group-drift` cells** since the new `push-walk`.
- **`🧰️fable-balance-b/landing/` is stale** for dancer and traveller: the live files are newer. That report's sentence "live and `landing/` are byte-identical" holds for the other six only.
- **The key poses of the traveller keep their old legs.** Lane `fable-balance-b` re-keyed the legs of the clip, not of the poses, so a key pose and the clip at its time differ by up to a few degrees in the legs. Arm and case now agree.
- The earlier finding stands: the check CLI samples nine times per clip only.

## Commands

- Re-pose trial of the traveller with every proof: `zsh K/traveller.sh -38 0.745`, then `zsh K/land.sh` (refuses unless all proofs are clean and the catalog file is the one the trial was made from). `repose.ts` restates two texts, so it runs once on a file that still has the old ones.
- Proof standard of a person: `zsh K/standard.sh <id>…` (`MEMORY=900` for a smaller grant): `measure.ts --poses`, `exact.ts`, then `D/prove.sh`; the proof is `…/REFIT-…/🗑️generated/D/proof/<id>.txt`.
- Dancer ops: `repo capacity run --memory=1000 --language=en -- zsh D/try.sh dancer "50 100"`, then `zsh D/land.sh dancer`.
- Closing evidence: `zsh K/final.sh`.
- Diagnoses: `zsh K/run.sh 500 geometry.ts <file> pull-walk 12`, `clearance.ts <file> pull-walk`, `ratio.ts <file> pull-walk arm-l forearm-l`, `lateral.ts <file> <scale> <clip> <time> [count] [view:axis…]`.

## Files

Catalog: `C/traveller-with-rolling-suitcase/🔣️.json`, `C/dancer/🔣️.json`.

Refit lane: `D/ops/dancer.json` (new), `D/ops/traveller-with-rolling-suitcase.json` (three ops and a note appended); proofs written by its own scripts under `…/REFIT-…/🗑️generated/D/` (`proof/`, `try/`, `tight/try/`, `landed/`, `backup/dancer.json`).

Ticket, `K`: `repose.ts`, `traveller.sh`, `land.sh`, `trial.sh`, `standard.sh`, `standard-inner.sh`, `before.sh`, `poses.sh`, `final.sh`, `run.sh`, `geometry.ts`, `clearance.ts`, `ratio.ts`, `lateral.ts`.

Scratch `T/🗑️generated/fable-balance-b2/` is deleted. Claims on the two catalog files are released.
