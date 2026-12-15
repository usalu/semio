# Lane fable-balance-a: structural balance of six human clips

Paths: `T` = this ticket folder, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `L` = `T/🧰️fable-balance-a`.

## Result

All eight red clips of the six assets are re-keyed by hand and landed in the live catalog (13 December, about 19:00; each live file was byte-equal to its before-version when it was replaced). On every grid I measured (9, 17, 33 evenly spaced times, the check's fine grid of key, contact, phase and event times with midpoints, and 481 evenly spaced times) no force residual is left. No rule, tolerance, test or check was touched.

| Asset | Clip | Before (fine grid) | After: residuals on 9/17/33/fine/481 | Friction used at most |
|---|---|---|---|---|
| worker-carrying-box | carry-walk | 5 of 25, up to 33 258 N | 0 | 67 % |
| worker-carrying-box | set-down | 1 of 9 (408 N at 0 s) | 0 | 46 % |
| person-pushing-bicycle | push-walk | 42 of 421, up to 11 397 N | 0 | 40 % |
| e-scooter-rider | kick-start | 6 of 259, up to 47 157 N | 0 | 73 % |
| elderly-with-cane | cane-gait | 1 of 129 (4 282 N) | 0 | 85 % |
| hiker-with-trekking-poles | uphill-walk | 6 of 85 | 0 | 55 % |
| person-in-winter-coat | stamp-feet | 4 of 21, up to 3 199 N | 0 | 60 % |
| person-in-winter-coat | walk-hands-in-pockets | 12 of 105 (see "Found on the way") | 0 | 55 % |

Check CLI on the live tree after landing: see "Final proof" at the end.

## What was wrong and what is keyed now

Every keyer is a kept script in `L` whose docstring states cause, numbers and choices. Each one reads a catalog file, writes a copy, and splices only the text of the clips (and key poses) it re-keys; every other byte of the file is kept (`splice.ts` proves it).

- **worker-carrying-box `carry-walk`** (`worker-carrying-box.ts`, `walk.ts`): ten key poses 0.11 s apart, each posed alone; joint angles were interpolated, not foot places, so the two planted feet of a double support disagreed about the pelvis and the planted root jumped between them (33 kN). Heel and sole were in contact together from the heel strike. Now 80 keys 13.75 ms apart: one smooth pelvis path (13 mm bob, 12 mm fore-aft sway), legs solved to planted feet (heel strike 8° toe-up, flat, heel-off, push-off 40° over the ball, minimum-jerk swing with 25 mm lift), heel and ball in contact together only while the foot is flat. The ten named key poses stay the keys of their instants and are re-posed (legs only). Cadence, stride and speed are unchanged; arms, trunk and carton keep what the clip showed.
- **worker-carrying-box `set-down`** (`set-down.ts`): the clip started at full speed out of the standing pose (408 N at 0 s) and stopped the carton within one key interval before touchdown (85 N at 2.19 s, between the check's instants). The first 0.6 s and the last 0.6 s before the carton touches the floor now run on a bent clock that starts and arrives with no speed; the keys between are untouched.
- **person-pushing-bicycle `push-walk`** (`person-pushing-bicycle.ts`): same double-support disagreement (11 kN at every key after a heel strike). The loop had 21 strides because 21 strides of 1.03 m are ten wheel turns. Now one stride is half a wheel turn (1.081 m in 0.96 s, 1.13 m/s), so the loop is two strides and one turn (1.92 s instead of 18.9 s; the closing key carries the turn, the tracks end at 1.92 s, phases and events are those of two strides). The frame rolls at constant speed; the pelvis rides on it (`walk-lift` 12 mm bob about a height 6 mm lower than the pose mean, `walk-shift` 12 mm sway); both arms are solved so the grips stay where the poses had them on the bar; legs as for the worker with 45° push-off. 80 keys per stride. The ten `walk-*` key poses are re-posed (legs, arm angles, lift, shift). The description states the two strides.
- **e-scooter-rider `kick-start`** (`e-scooter-rider.ts`): the glide ended with a speed step in the last 25 ms (47 kN); the kicking foot landed and left at speed, and the planted foot wandered 0.7 mm between keys 25 ms apart. Now the motor phase is re-integrated to settle at 11 km/h before the clip ends (last key linear), the foot lands on a minimum-jerk path with a key 12.5 ms before the landing, keys 12.5 ms apart during the stand, flat stand, pivot about the ball, one key after lift-off with the ball 0.15 mm over its place so the spline does not dip under the road, and a 6 mm hip drop while the foot is down. The description gains "and settles at 11 km/h".
- **elderly-with-cane `cane-gait`** (`elderly-with-cane.ts`): the cane tip is the earliest contact, so the engine blended cane to left ball and never crossfaded to the right heel, which crept 1.1 mm and gave a 1.2 mm root jump at 1.088 s (4.3 kN). A key is added at 1.088 s; the leading heels and balls drive the root, and cane arm and trailing legs are solved so cane tip and trailing balls stay over their places while they are in contact (largest change of a joint angle 0.7°).
- **hiker-with-trekking-poles `uphill-walk`** (`hiker-with-trekking-poles.ts`): the pelvis rose slowly and fell 63 mm in 0.15 s before each heel strike (faster than free fall, so ball and pole would have had to pull), the leading ball dipped under the ground when its contact began, and with keys 38 ms apart a standing foot wandered up to 1.4 mm. Now 108 keys and the closing key: smooth pelvis path with the same lowest and highest height, legs solved to planted feet with the clip's timing (ball on at 0.153 s together with the pole, heel-off at 0.434 s instead of 0.469 s, toe-off 0.883 s), heel strike 3° toe-up and 50 mm closer to the pelvis, 120 mm swing lift (the clip showed 154 mm), pole tips at the places the clip showed, arms solved to them.
- **person-in-winter-coat `stamp-feet`** (`person-in-winter-coat.ts`): the lifts started and landed at full speed. All keys are now `smooth` on a minimum-jerk lift and a softened set-down, keys 25 ms apart (12.5 ms at the edges); the named poses stay at 0.4 s and 1.6 s. New en/de description.

Natural motion: no foot is frozen and none slides (planted anchors move at most 0.14 mm on the scooter, 0.5 mm on the cane tip, under 0.1 mm elsewhere, and stay within 0.01 mm of the ground on the re-keyed walks). Volumes and 2D drawings are untouched: only clips and key poses changed, the rigs, representations and volumes are byte-identical.

## Found on the way

1. **The live catalog files were the committed state (HEAD of 12 December), not the state of the earlier lanes.** `person-in-winter-coat` `walk-hands-in-pockets` was red again (12 of 105 on the fine grid, the old contact times) and so is `walking-commuter` `walk-cycle` (12 of 105), which is not my asset. I re-ran the gait lane's `walker.ts person-in-winter-coat` and landed its walk together with my `stamp-feet`. The other walkers of the gait lane probably need the same re-run.
2. **`e-scooter-rider` and `person-pushing-bicycle` carry print-suitability findings that do not come from the clips**: `suitability-feature 1:500 shoe-toe-sole-r: 0.168 mm < 0.2 mm` (scooter; the unmodified live file shows the same line), `suitability-feature 1:500 forearm-r: 0.190 mm` and `1:200 tail-lamp: 0.198 mm` (bicycle). Suitability is measured in the non-key poses only, which I did not change. `multiview-MH-3.md` reports the bicycle `✓` with md5 `c6e49967`; the live file before my landing had md5 `d13ac165` (= HEAD), so the multiview/silhouette fixes of these two files are not in the tree. They are 2D print work outside this lane; until they are restored the check CLI prints `✗` for these two assets for that reason alone.
3. If an older lane's version of one of the six files is restored, do not copy my landing file over it: run `bun L/transplant.ts <L/before/…> <L/landing/…> <restored file> <out>` (carries exactly my clips and key poses by id and refuses if the target changed them too), or re-run the keyer on the restored file if its rig differs (the keyers solve the legs from the rig they are given).

## Files

Changed in the catalog (`S/🗂️catalog/👤️humans/<id>/🔣️.json`): `worker-carrying-box` (clips `carry-walk`, `set-down`; ten `walk-*` key poses), `person-pushing-bicycle` (clip `push-walk`; ten `walk-*` key poses), `e-scooter-rider` (clip `kick-start`), `elderly-with-cane` (clip `cane-gait`), `hiker-with-trekking-poles` (clip `uphill-walk`), `person-in-winter-coat` (clips `stamp-feet`, `walk-hands-in-pockets`).

Kept in `L`:
- `landing/👤️humans/<id>/🔣️.json` and `before/👤️humans/<id>/🔣️.json` for the six assets.
- Keyers: `worker-carrying-box.ts`, `set-down.ts`, `person-pushing-bicycle.ts`, `e-scooter-rider.ts`, `elderly-with-cane.ts`, `hiker-with-trekking-poles.ts`, `person-in-winter-coat.ts`.
- Shared: `walk.ts` (heel-to-toe step on full offsets, contact spans of a stride), `ik.ts` (placement by Newton on the engine's own chain), `splice.ts` (byte-preserving copy), `transplant.ts`, `kin.ts` (diagnosis: anchors, angles, d'Alembert forces, forces by bone).
- Runners: `env.sh`, `q.sh`, `batch.sh` (several tools under one capacity grant), `check.sh`, `stage.sh` (check CLI on a staged catalog root).

## Evidence commands

- Reproduce and measure a clip of a file: `zsh L/q.sh 400 <gaits>/scan.ts …` and the `measure` lines every keyer prints (grids 9, 17, 33, fine, 481).
- Re-key (worker, two steps): `bun L/worker-carrying-box.ts <catalog file> <a.json>` then `bun L/set-down.ts <a.json> <out.json>`; the others `bun L/<asset>.ts <catalog file> <out.json>`; winter coat: `walker.ts person-in-winter-coat` of the gait lane first, then `bun L/person-in-winter-coat.ts <walker copy> <out.json>`. All under `repo capacity run --memory=500`.
- Staged proof before landing: `zsh L/stage.sh <stage root> <id>=<file>…` gave `✓ person-in-winter-coat`, `✓ elderly-with-cane`, `✓ worker-carrying-box`, and for `e-scooter-rider` and `person-pushing-bicycle` no clip line, only the suitability lines of finding 2.

## Final proof on the live tree

`repo capacity run --memory=1500 --language=en -- bun S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --asset <id>` for each of the six, after landing (live files byte-equal to `L/landing`):

```
✓ elderly-with-cane (1/1)
✗ e-scooter-rider (1/1)
  suitability-feature 1:500 shoe-toe-sole-r: 0.168 mm < 0.2 mm
✓ hiker-with-trekking-poles (1/1)
✗ person-pushing-bicycle (1/1)
  suitability-feature 1:500 forearm-r: 0.190 mm < 0.2 mm
  suitability-feature 1:200 tail-lamp: 0.198 mm < 0.2 mm
✓ worker-carrying-box (1/1)
✓ person-in-winter-coat (1/1)
```

No clip line (force residual) is left for any of the six. Four assets are `✓`.

## Left open

- `e-scooter-rider` and `person-pushing-bicycle` stay `✗` because of the three print-suitability findings above, which were in the committed files before this lane and are not caused by a clip (finding 2). They need the 2D refit of the multiview/silhouette lanes to be restored or redone; I did not touch drawings.
- `walking-commuter` `walk-cycle` (and probably the other walkers of the gait lane) is red again in the live tree (finding 1); not one of my assets.
- The bicycle loop is now 1.92 s instead of 18.9 s; nothing in `S` besides the asset refers to the old duration (searched the modules, tests and fixtures for the asset id).

## Follow-up: moment balance (coordinator request, 13 December evening)

Not achieved, nothing landed for it. What I measured with `T/🧰️fable-balance-c/moments.ts` (the solver's own note "Unbalanced", forces or moments) and with `L/kin.ts … residual` (all six residuals, full reactions):

| File | States | Unbalanced |
|---|---|---|
| person-pushing-bicycle, before-version (25 times) | 94 | 15 |
| person-pushing-bicycle, live with my clip (49 times) | 166 | 47 |
| e-scooter-rider, before-version (25 times) | 83 | 3 |
| e-scooter-rider, live with my clip (49 times) | 155 | 5 |
| worker-carrying-box, live (49 times) | 162 | 62 |
| elderly-with-cane, live (49 times) | 107 | 36 |
| hiker-with-trekking-poles, live (49 times) | 101 | 32 |
| person-in-winter-coat, live (49 times) | 157 | 73 |
| parent-with-stroller (gait lane, 25 times) | 90 | 25 |
| office-worker-carrying-laptop (gait lane, 25 times) | 57 | 25 |
| jogger (25 times) | 77 | 49 |
| walking-commuter (25 times) | 83 | 25 |

The unbalanced moments are not specific to my clips or to these two assets: every walking or running person of the catalog has them, the walks the gait lane proved included, and so do key poses and standing poses nobody touched in this lane (`loading-right`, `passing-right` of the cane walker, `passing-left`, `stamping-feet` of the winter coat, `uphill-stride` of the hiker). The check CLI tests forces only, which is why they never showed. Three causes:

1. **Sideways (about the walking direction), 30 to 130 N·m in every single support.** A foot stands 7 to 11 cm beside the line of the centre of mass and its contact patch is 5 cm wide to either side, and the rigs have no sideways translation (offsets are angle, abduction, twist, dx, dy), so the body cannot sway over the standing foot. For the bicycle the centre of mass also includes the 15 kg of the bicycle beside the person, and the tyres are not contacts of the clip.
2. **Pitch, 20 to 200 N·m around heel strike and late in single support.** The resultant leaves the heel or ball patch: the body would have to fall onto the next foot exactly as an inverted pendulum does; the keyers place feet and a smooth pelvis and do not steer that resultant.
3. **Scooter.** The tyres take N · 0.02 m each (about 17 N·m together). `L/lean.ts` leans the trunk so the centre of mass is over the tyre line whenever the kicking foot is in the air (up to 7.6° of lean for 14 mm). That is not enough: the sideways acceleration of trunk and leg asks for up to 46 N·m while the lean comes in, and the first push at 0.8 s (already in the committed clip) leaves 76 N·m about the vertical axis. 41 of 491 states stay unbalanced, so I did not land it.

What it takes, as I see it: a modelling decision for all walkers, then a keyer that steers the resultant, not a touch-up of two clips. Concretely (a) a sideways channel in the walking rigs (a prismatic bone across the walking direction, as `walk-shift` is along it) or a step width under 5 cm to either side, (b) a walk keyer that plans the centre of mass from the support patches (resultant inside the patch at every key, sideways and along) and solves the legs to it as `walk.ts` does now, (c) a rule in the check CLI so it stays proven. That is a lane of its own across about twenty people; I recommend opening it instead of forcing these two files.

State of the six files from this lane: unchanged since the landing above (force balance clean). I did not edit the two files `fable-print-refit` is working on, so there is nothing to merge; the live check CLI of scooter and bicycle depends on that lane's suitability fixes alone.

Added in `L`: `lean.ts` (the attempt, documented as not landed), `kin.ts` gained `residual`.
