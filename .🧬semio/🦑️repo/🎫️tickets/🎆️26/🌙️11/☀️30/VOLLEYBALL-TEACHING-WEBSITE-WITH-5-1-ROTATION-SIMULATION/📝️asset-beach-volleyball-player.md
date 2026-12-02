# 📝️ Asset `beach-volleyball-player`

Asset: `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json` (`semio.staffage/v2`, style realistic, completion `authored`).
Generator (kept): `🧰️scripts/beach-volleyball-player/` in this ticket.

| file | purpose |
|---|---|
| `beach-volleyball-player.ts` | derives the figure, solves the poses, writes clips, asset and `manifest-row.json` |
| `dsl.ts` | design language of poses and clips |
| `designs.ts` | 73 pose designs (23 named, 50 key poses) |
| `clips.ts` | 22 clip designs |
| `manifest-row.py` | splices only this asset's row into the catalog manifest |
| `contract.ts` | measures the clip contract below from the asset |
| `render.ts`, `crop.ts`, `probe-*.ts` | verification sheets and probes |

Run: `repo tools exec bun -- <ticket>/🧰️scripts/beach-volleyball-player/beach-volleyball-player.ts [--no-save]`, then `python3 manifest-row.py`.

## Figure

- Right-handed athlete, 1.90 m from sole to crown, 88 kg, male build, derived from the catalog jogger (factor 1.044, de Leva masses re-weighted).
- Kit: tank top (material `jersey`, title Jersey / Trikot, for team colours), board shorts (`shorts-fabric`), sun visor with brim (`visor-fabric`, brim down to 1:100), sunglasses (`lens`, 1:50 only), bare arms, legs and feet (`skin`).
- Faces +x (the net), y up, z to the player's left. Root bone `sand`: y = 0 is the sand surface. The foot contact anchors lie 20 mm above the soles, so the soles sink 20 mm into the sand in every grounded pose.
- Hips ride on prismatic bones `hip-lift` (y), `hip-shift` (x), `hip-side` (z). Every jump and every step of a clip is inside the clip.
- Index and middle finger have bones of their own (`index-l/r`, `middle-l/r`) beside `fingers-l/r` (ring and little finger), so the block signals show. The fingers are drawn separately at 1:50 only.
- Default pose `standing`, default clip `ready-stance`, default scale 100. Dimensions 1.9 x 0.347 x 0.477 m (height, depth along x, width).
- All four scales 50, 100, 200, 500 are authored in representations and volumes.

## Anchors

Ball contact (kind `attachment`):

| id | bone | meaning |
|---|---|---|
| `contact-hitting-hand` | `hand-r` | centre of the right palm: spike, serves, cut shot, roll shot, sky ball (heel of the fist), right hand of the block |
| `contact-platform` | `forearm-r` | midpoint of the forearm platform on the surface the ball meets (measured in the pass pose): pass, bump set, dig, sprawl, one-arm contact of the sand dive |
| `contact-hands` | `hand-r` | ball centre of the hand set: midway between the palms, lifted along the palm normals for a ball of radius 0.107 m |
| `ball-palm-l` | `hand-l` | centre of the left palm: toss release, left hand of the block |
| `ball-fingers-l`, `ball-fingers-r` | `middle-l/r` | finger pads: tip |
| `ball-knuckles-r` | `middle-r` | knuckles of the bent fingers: pokey |

The first three ids are the ones shared with the indoor player. For palm, finger and platform anchors the ball centre is one ball radius off the anchor along the surface normal. `contact-hands` already is the ball centre.

Sand contact (kind `contact`): `contact-l/r`, `heel-l/r` (feet), `sternum`, `knee-l/r`, `palm-l/r`. Others inherited: `grip-l/r`, `mouth`, `nostrils`, `crown`, `lumbar`.

## Named poses

`ready`, `standing`, `spike-contact`, `tip-contact`, `cut-contact`, `roll-contact`, `pokey-contact`, `block-ready`, `block-penetrate`, `serve-stance`, `float-contact`, `topspin-contact`, `skyball-contact`, `set-contact`, `pass-contact`, `dig-contact`, `sprawl-down`, `dive-flight`, `signal-line` (one finger), `signal-angle` (two fingers), `signal-no-block` (fist), `signal-ball` (open hand), `celebrate-arms-up`.

## Clip contract (measured from the asset by `contract.ts`)

Times are seconds from the clip start. Forward, height and left are the position of the contact anchor at the contact instant relative to the root (the `sand` point where the clip starts). Travel is the forward displacement of the hips over the clip (per cycle for the walk). Clips are not baked in place: a clip starts at the root, and the choreographer adds `travel` to the root when the clip ends.

| clip | duration s | loop | release s | take-off s | contact s | landing s | contact anchor | forward m | height m | left m | travel m |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `ready-stance` | 1.200 | yes | – | – | – | – | – | – | – | – | 0.00 |
| `shuffle-step` | 0.400 | yes | – | – | – | – | – | – | – | – | 0.00 |
| `approach-spike` | 2.449 | no | – | 1.08 | 1.399 | 1.719 | `contact-hitting-hand` | 2.15 | 2.67 | -0.14 | 1.83 |
| `tip` | 2.449 | no | – | 1.08 | 1.399 | 1.719 | `ball-fingers-r` | 2.06 | 2.74 | -0.15 | 1.83 |
| `cut-shot` | 2.449 | no | – | 1.08 | 1.399 | 1.719 | `contact-hitting-hand` | 2.25 | 2.61 | 0.01 | 1.83 |
| `roll-shot` | 2.449 | no | – | 1.08 | 1.399 | 1.719 | `contact-hitting-hand` | 2.04 | 2.67 | -0.16 | 1.83 |
| `pokey` | 2.449 | no | – | 1.08 | 1.399 | 1.719 | `ball-knuckles-r` | 2.13 | 2.72 | -0.14 | 1.83 |
| `block-jump` | 1.701 | no | – | 0.48 | 0.766 | 1.051 | `contact-hitting-hand` | 0.46 | 2.55 | -0.12 | -0.00 |
| `float-serve` | 1.600 | no | 0.45 | – | 0.850 | – | `contact-hitting-hand` | 0.39 | 2.12 | -0.15 | 0.14 |
| `topspin-serve` | 1.900 | no | 0.50 | – | 1.050 | – | `contact-hitting-hand` | 0.37 | 2.19 | -0.14 | 0.40 |
| `jump-serve` | 2.535 | no | 0.40 | 1.25 | 1.543 | 1.835 | `contact-hitting-hand` | 2.16 | 2.58 | -0.14 | 1.83 |
| `jump-float-serve` | 2.098 | no | 0.80 | 0.94 | 1.179 | 1.418 | `contact-hitting-hand` | 1.55 | 2.45 | -0.15 | 1.13 |
| `sky-ball-serve` | 1.500 | no | 0.58 | – | 0.620 | – | `contact-hitting-hand` | 0.04 | 1.07 | -0.38 | 0.00 |
| `overhand-set` | 1.200 | no | – | – | 0.500 | – | `contact-hands` | 0.30 | 1.82 | -0.00 | 0.00 |
| `bump-set` | 1.200 | no | – | – | 0.500 | – | `contact-platform` | 0.55 | 1.18 | 0.00 | 0.00 |
| `forearm-pass` | 1.050 | no | – | – | 0.420 | – | `contact-platform` | 0.71 | 0.98 | -0.00 | 0.00 |
| `dig` | 1.050 | no | – | – | 0.380 | – | `contact-platform` | 0.41 | 0.53 | 0.63 | 0.00 |
| `sprawl` | 2.050 | no | – | – | 0.380 | – | `contact-platform` | 1.58 | 0.31 | -0.00 | 0.93 |
| `sand-dive` | 2.400 | no | – | 0.40 | 0.540 | – | `contact-platform` | 2.41 | 0.40 | -0.07 | 1.73 |
| `hand-signal` | 5.000 | no | – | – | – | – | – | – | – | – | 0.00 |
| `celebrate` | 2.400 | no | – | – | – | – | – | – | – | – | 0.00 |
| `side-switch-walk` | 1.100 | yes | – | – | – | – | – | – | – | – | 1.45 |

Notes on the contract:

- Jump heights on sand (hip rise after take-off): spike and shots 0.50 m, jump serve 0.42 m, block 0.40 m, jump float serve 0.28 m. Flight time is 2·√(2h/g); the contact is at the top of the flight.
- `block-jump`: both palms meet the ball; the events name `contact-hitting-hand` and `ball-palm-l`.
- `overhand-set`: ball in the hands from 0.50 s to the release at 0.64 s.
- `sky-ball-serve`: the player stands side-on (left shoulder to the net), so the contact is 0.38 m to the right of the root.
- `dig` goes to the left (contact 0.63 m left of the root); `shuffle-step` runs to the left in place at a nominal 0.50 m per 0.4 s cycle. Mirror both for the right.
- `hand-signal` phases: `reach-back` 0 to 0.9, `line` 0.9 to 1.7, `angle` 1.7 to 2.7, `ball` 2.7 to 3.7, `no-block` 3.7 to 4.5, `to-the-net` 4.5 to 5.0. Each signal is held 0.6 s (line 0.9 to 1.5, angle 1.9 to 2.5, ball 2.9 to 3.5, no block 3.9 to 4.5).
- `side-switch-walk` uses planted root motion (`advanceM` 1.4518 m per 1.1 s cycle, 1.32 m/s).
- Every ball contact is a `motion` event titled "Ball contact: ..." whose `target` is the anchor. Toss releases are `motion` events ("Ball leaves the tossing hand" / "holding hand"). Take-off is a `contact-off` event, landing a `contact-on` event. Flights are `ballistic` phases.
- The rally contract lists `back-set`; this asset has no such clip.

## Differences to the rally contract file

`🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🟦️.ts` holds shorter durations and assumes clips baked in place. The beach clips are longer (slower approach in sand, landing and recovery included) and travel. The table above is the source for the beach rows.

## Verification

- `🩺️check --asset beach-volleyball-player`: green (validation, 23 poses, 22 clips x 9 instants, thermal, structure, 7 modes, 3 views, 4 scales, print suitability).
- Silhouette guard of the default pose (drawing against volume): IoU 0.933 to 0.985, Hausdorff within two features at every scale.
- Sheets of side, front and plan views of key poses and clip frames were rendered and read (approach and spike, block, serves, set, pass, dig, sprawl, sand dive, signals, walk, shuffle); fixes made from them: toes flat on the sand when on the ball of the foot, hips behind the feet in every squat, shorter cocked arm, prone and kneeling legs clear of the sand, shorter dive.

## Known limits

- The sunk part of the foot is drawn (there is no sand shape in the asset); the court asset hides it.
- Shapes on bones that pitch far (pelvis, hands) are extruded plates in plan; their plan outline in strongly bent poses is approximate. The default pose is `standing` for that reason.
- The tank top keeps the source's shirt outline with bare shoulder caps; there are no strap cut-outs.
- Signal fingers are visible at 1:50 only.
