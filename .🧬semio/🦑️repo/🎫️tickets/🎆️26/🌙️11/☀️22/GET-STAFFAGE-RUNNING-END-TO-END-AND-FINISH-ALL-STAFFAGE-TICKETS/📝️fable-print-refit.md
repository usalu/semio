# Lane fable-print-refit: print suitability of two humans at 1:500 and 1:200

Paths: `T` = this ticket folder, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `P` = `T/🧰️fable-print-refit`.

## Result

Both assets are refitted by hand, landed in the live catalog (13 December, about 20:50; each live file was byte-equal to its before-copy when it was replaced) and the check CLI prints `✓` for both. The silhouette guard (`measure.ts`) passes for both at every scale; with `--poses` the scales drawn anew pass in every pose and thirteen rows of other scales and poses miss exactly as they did before this lane (see "Left open"). No rule, tolerance, test or check was touched, and no clip or pose: the clips of `fable-balance-a` are byte for byte those it landed.

| Asset | Finding before | After | What was drawn anew |
|---|---|---|---|
| `e-scooter-rider` | 1:500 `shoe-toe-sole-r` 0.168 mm | `✓`, 1:500 min feature 0.209 mm (the handlebar knob, as before) | 1:500: sole and upper are one mass per foot bone, in the drawing and in the body volume |
| `person-pushing-bicycle` | 1:500 `forearm-r` 0.190 mm | `✓`, 1:500 min feature 0.204 mm (fork, as before) | 1:500 side elevation: both forearms take a 0.16 mm outline |
| `person-pushing-bicycle` | 1:200 `tail-lamp` 0.198 mm | `✓`, 1:200 min feature 0.204 mm (rear hub, as before) | 1:200: the tail lamp housing is 50 mm deep instead of 40 mm, in the drawing and in the body volume |

## Diagnosis (measured, not guessed)

`P/feature.ts` repeats the feature loop of `measureSuitability` and lists every filled shape per pose and viewpoint with its visible width, the box of its visible part, its pen and the shapes painted over it.

- **Scooter, 1:500, pose `waiting-foot-down`, side and front elevation.** Since the re-derivation of 2 December every scale draws a shoe as four lofts (rear upper, rear sole, toe upper, toe sole), although the `merged` decision of 1:500 already said the shoe is one mass. The 11 mm sole is 0.022 mm on paper; with the foot flat on the ground the toe sole is a strip 0.038 mm high that nothing covers (0.038 + 0.13 mm pen = 0.168 mm). The other three soles pass only because their feet are tilted in every pose.
- **Bicycle, 1:500, side elevation, poses `parking-touchdown` (0.204), `parking-takes-weight` (0.198), `parking-raises-wheel` (0.190).** The shapes are identical to the drawing proven on 25 November (commit `9b948fc54a42`); the six parking poses of 2 December are new. In them the walker stands close behind the handlebar: the upper arm hangs over the elbow and the swept-back near grip (`handlebar-r-4`, `handlebar-r-5` with their 0.15 mm outline) runs along the right forearm, so only a strip of sleeve 0.06 mm high is left under the grip.
- **Bicycle, 1:200, plan, poses `pushing-bicycle`, `standing-with-bicycle`, `parking-touchdown` (0.202), `parking-takes-weight` (0.198).** Seen from above the 40 mm deep tail lamp stands 25 mm (0.13 mm) proud of the rear mudguard, and the outline of the mudguard inks 0.075 mm of that: 0.05 mm of lamp are left. Three poses passed by 0.002 mm, the pitched bicycle of `parking-takes-weight` did not.

## What is drawn now

Each refit is a kept script in `P` whose docstring states finding, cause and decision. It reads a catalog file and writes a copy in which only the named values are rewritten; every other byte is kept (`splice.py` proves that the copy parses to the edited document).

- **`e-scooter-rider` 1:500** (`P/e-scooter-rider.py`). Each foot keeps two shapes, the shoe on the foot bone and the toe box on the forefoot bone, so the kicking foot still rolls off; each takes its sole in: every loft section of the upper grows down to the underside of its sole section and out to the width of the sole (superellipse exponent 2.8 between the 2.4 of the upper and the 3.2 of the sole). The four sole shapes are gone from the three views and the four sole solids from the body list of 1:500. Drawing and body are the same lofts (D54), so both carry the same sections; the script refuses if they differ. Flat on the ground the toe box is now 35 mm high (0.07 mm), which a 0.13 mm outline carries to exactly 0.2 mm, so the four shoe shapes are drawn with a 0.16 mm pen, as the shoes of the 25 November drawing were (worst shoe 0.24 mm). Decisions rewritten in en and de: `representations.500.decisions.merged`, `.thinElements`, `volumes.500.decisions[1]`. The thermal solids of 1:500 refer to the uppers (`of`), which now include the sole; nothing referred to the sole solids. The other scales are untouched.
- **`person-pushing-bicycle` 1:500** (`P/person-pushing-bicycle.py`). The arm is 3D true and its place is right, so nothing is moved or merged: as for the tubes (0.15 mm), the fork and the pelvis (0.16 mm) and the toes (0.14 mm) of this drawing, the outline carries the thin part. `forearm-l` and `forearm-r` of the side elevation take `penMm` 0.16 (one line weight for the pair); the strip prints at 0.22 mm. Silhouette and volume are unchanged. Decisions rewritten in en and de: `representations.500.decisions.thinElements`, `.styles`.
- **`person-pushing-bicycle` 1:200** (same script). Typified as a draughtsman thickens a small part at that scale: the lamp housing is 10 mm deeper to the rear along its own axis (20° above the horizontal). The one profile of the three views and the body box of 1:200 (`size` 0.05 × 0.05 × 0.045 m, centre moved 5 mm) take the same 10 mm, so drawing and volume stay one body; the thermal solid refers to the box. 0.1 mm now stand proud of the mudguard in the plan (0.25 mm with the pen). The bounding box of the default pose grows from 1.8734 m to 1.8828 m against the declared 1.868 m, inside the one-feature gate of 30 mm. Decisions rewritten in en and de: `representations.200.decisions.thinElements`, `volumes.200.decisions[6]`.

## Evidence

All heavy commands ran under `repo capacity run` with 800 to 1200 MB (a 1500 MB request did not start within six minutes, the smaller ones started at once).

1. Before: `zsh P/q.sh 900 feature.ts P/before/👤️humans/<id>/🔣️.json 500,200 0.3` gave `1:500 UNSUITABLE … shoe-toe-sole-r 0.168` (scooter), `1:500 UNSUITABLE … forearm-r 0.190` and `1:200 UNSUITABLE … tail-lamp 0.198` (bicycle), with the poses, viewpoints and covering shapes quoted above.
2. Trial copies: `python3 P/<id>.py P/before/👤️humans/<id>/🔣️.json <trial>`, then `feature.ts <trial> 500,200`: `1:500 suitable … feature 0.209` (scooter), `1:500 suitable … feature 0.204` and `1:200 suitable … feature 0.204` (bicycle); no forearm, tail lamp or shoe is listed below 0.21 mm any more.
3. Silhouette guard on the trial copies (`P/measure-file.ts`, the measurement of `measure.ts --poses` for a file outside the catalog): scooter 1:500 identical to before in all four poses (IoU 0.944 to 0.969, all PASS); bicycle 1:200 all nine poses PASS, IoU 0.952 to 0.979 (before 0.951 to 0.979), Hausdorff at most 0.0521 m of 0.06 m allowed (before 0.0518 m).
4. Staged check CLI before landing (`zsh P/stage.sh 1100 e-scooter-rider <trial>`, `zsh P/stage.sh 1200 person-pushing-bicycle <trial>`): `✓` for both.
5. Landing: `P/<id>.py` run on the live file gave the proven trial byte for byte; the live file was byte-equal to `P/before` and was replaced through a temp file and a rename. sha256 (first 16 digits): scooter `02669ac24c965143` → `13bf413111170b3b`, bicycle `37e8006be41c0dce` → `da192b86a0439179`.
6. Final proof on the live tree, `repo capacity run --memory=1100 --language=en -- repo tools exec bun -- "S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id>`:

```
✓ e-scooter-rider (1/1)
  1:500 authored, suitable under office-laser: min stroke 0.130 mm, min gap – mm, min feature 0.209 mm
  1:200 authored, suitable under office-laser: min stroke 0.180 mm, min gap – mm, min feature 0.230 mm
  1:100 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.343 mm
  1:50 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.310 mm
✓ person-pushing-bicycle (1/1)
  1:500 authored, suitable under office-laser: min stroke 0.130 mm, min gap – mm, min feature 0.204 mm
  1:200 authored, suitable under office-laser: min stroke 0.150 mm, min gap – mm, min feature 0.204 mm
  1:100 authored, suitable under office-laser: min stroke 0.130 mm, min gap – mm, min feature 0.213 mm
  1:50 authored, suitable under office-laser: min stroke 0.100 mm, min gap 0.831 mm, min feature 0.214 mm
```

7. Final silhouette guard on the live catalog, `measure.ts --poses e-scooter-rider` and `measure.ts --poses person-pushing-bicycle` of `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou`: exit code 0, all eight rows PASS (default pose, the four scales of both assets):

```
e-scooter-rider 1:500 cruising … elevation iou 0.954 h 0.0216 | front iou 0.965 h 0.0229 | plan iou 0.947 h 0.0226 PASS
e-scooter-rider 1:200 cruising … elevation iou 0.984 h 0.0212 | front iou 0.979 h 0.0270 | plan iou 0.960 h 0.0269 PASS
e-scooter-rider 1:100 cruising … elevation iou 0.985 h 0.0187 | front iou 0.981 h 0.0225 | plan iou 0.976 h 0.0212 PASS
e-scooter-rider 1:50 cruising … elevation iou 0.987 h 0.0126 | front iou 0.987 h 0.0135 | plan iou 0.974 h 0.0133 PASS
person-pushing-bicycle 1:500 pushing-bicycle … elevation iou 0.961 h 0.0264 | front iou 0.963 h 0.0157 | plan iou 0.937 h 0.0366 PASS
person-pushing-bicycle 1:200 pushing-bicycle … bbox 1.8828/1.7903/0.8926 ok | elevation iou 0.958 h 0.0515 | front iou 0.973 h 0.0198 | plan iou 0.957 h 0.0265 PASS
person-pushing-bicycle 1:100 pushing-bicycle … elevation iou 0.978 h 0.0187 | front iou 0.985 h 0.0262 | plan iou 0.966 h 0.0240 PASS
person-pushing-bicycle 1:50 pushing-bicycle … elevation iou 0.982 h 0.0094 | front iou 0.988 h 0.0133 | plan iou 0.986 h 0.0131 PASS
```

   With `--poses` (every non-key pose) on the live catalog: scooter 11 PASS and 5 FAIL, bicycle 28 PASS and 8 FAIL. `measure-file.ts` on the before-copies gives the same counts and the same failing rows (compared by scale and pose), so this lane added none and cured none; the scales it drew pass in every pose (scooter 1:500 four of four, bicycle 1:200 nine of nine).
8. Looked at: `zsh P/look.sh <file> <id> <out> <scale> <pose>…` renders side elevation, front elevation and plan from the product preview (light-solid) and cuts the drawing out enlarged. Compared before and after: scooter 1:500 `waiting-foot-down` and `kicking-off` (before: a pale sole line under each shoe; after: one shoe mass per foot, the toe still bends in `kicking-off`), bicycle 1:200 `parking-takes-weight` plan (the lamp block behind the rear mudguard is visibly deeper and reads as a part of its own), bicycle 1:500 `parking-raises-wheel` (figure unchanged in the solid view, as intended: only the outline weight of the forearms changed). The before files had to be drawn with `PROFILE=large-format-plot`, because the product refuses an unsuitable drawing under the default profile and shows an explanation card.

## Files

Changed in the catalog:
- `S/🗂️catalog/👤️humans/e-scooter-rider/🔣️.json` (`representations.500.geometry`, `representations.500.decisions.merged`, `.thinElements`, `volumes.500.body`, `volumes.500.decisions[1]`)
- `S/🗂️catalog/👤️humans/person-pushing-bicycle/🔣️.json` (`representations.500.geometry.elevation` forearms, `representations.500.decisions.thinElements`, `.styles`, `representations.200.geometry.{elevation,front,plan}` tail lamp, `representations.200.decisions.thinElements`, `volumes.200.body` tail lamp, `volumes.200.decisions[6]`)

Kept in `P`:
- `before/👤️humans/<id>/🔣️.json`, `landing/👤️humans/<id>/🔣️.json` for both assets.
- Refits: `e-scooter-rider.py`, `person-pushing-bicycle.py`; shared `splice.py` (byte-preserving rewrite of named values).
- Tools: `feature.ts` (feature width per pose, viewpoint and shape, with the covering shapes), `measure-file.ts` (silhouette guard of a file), `look.sh` with `svg-png.ts` (enlarged drawings), `stage.sh` (check CLI on a staged catalog), `q.sh`, `batch.sh`, `env.sh`.

## Left open, found on the way

- **Thirteen rows of `measure.ts --poses` missed the silhouette gate before this lane and still do**, none at a scale and pose this lane drew: scooter 1:100 `kicking-off`, `waiting-foot-down` and 1:50 `kicking-off`, `waiting-foot-down`, `braking` (Hausdorff over two features of 15 and 7.5 mm, IoU 0.944 to 0.987); bicycle 1:50 in seven standing and parking poses (Hausdorff 0.017 to 0.040 m against 0.015 m) and 1:500 `parking-touchdown` plan (IoU 0.919 against 0.92, the volume and drawing of 2 December, untouched here). The default-pose gate, which is what `measure.ts` checks without `--poses`, is clean. They are work for the lane that owns the poses of 2 December (1:50 and 1:100 drawing against volume in the non-default poses).

- **Margins stay thin at 1:500 for parts this lane did not touch.** The smallest features after the refit are 0.204 mm (bicycle: fork blades and handlebar segments in the front elevation, the front wheel edge-on) and 0.209 mm (scooter: handlebar knob). They pass and are the state of 25 November, but a new pose can push them under 0.2 mm the way the parking poses did with the forearm.
- **`validateRanges` (the ends of a `validRange`, 1:1000 for the 1:500 band) is not part of the check CLI.** At 1:1000 the thin bicycle parts above (fork blade 0.022 mm + 0.16 mm pen) cannot reach 0.2 mm by the same arithmetic, before and after this lane. If that rule becomes a gate, the 1:500 bicycle needs a real typification of its frame (or a narrower band with a symbol beyond it), which is a redraw of the bicycle, not of the two shapes of this task.
- The renditions in `🎭️styles` carry their own shoe, lamp and forearm shapes and were not touched; `validateRendition` inside the check CLI is clean for both assets.
