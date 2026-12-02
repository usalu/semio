# 📝️ Asset: `👤️humans/volleyball-player`

Indoor volleyball player, right-handed, 1.92 m and 84 kg, in jersey, shorts, knee pads, crew socks and court shoes. File: `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player/🔣️.json` (`semio.staffage/v2`, realistic style only, all four scales authored for representations and volumes, `completion: authored`). Manifest row `volleyball-player`, collections `sports-and-leisure` and the new `volleyball`.

## How it is made

- Generator: `🧰️scripts/VP/volleyball-player.ts` (run with `🧰️scripts/VP/run.sh volleyball-player.ts [--manifest] [--no-save] [--only clip,clip]`, about 6 minutes). Parts: `figure.ts` (body, kit, knee pads, rig, anchors, drawing from the body), `motion.ts` (keyframe tracks, ballistic flights, inverse kinematics), `clips.ts` (the sixteen clip designs and the named poses). It imports the authoring library of the human wave (`☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07`) and does not copy it.
- Body: the athletic figure of the catalog jogger, scaled by 1.055 to 1.92 m, de Leva masses re-weighted to 84 kg. Armband removed. Knee pads are new parts at every scale: side outline, revolved front and plan profile and a loft at 1:50, 1:100 and 1:200, merged into the shank at 1:500. A thermal region `knee-pads` (12 mm EVA foam) takes its area from `leg-skin`.
- Materials: `jersey` (title "Jersey" / "Trikot", torso and sleeves, for team colours), `nylon-clothing` (shorts and sweatband), `leather-shoe` (court shoes), `cotton-clothing` (socks), `pad-foam` (knee pads), `skin`, `hair`.
- Drawing equals volume: every filled part with a loft or capsule body solid of its scale is drawn as a `loft` shape with the sections of that solid, because the hip of this figure turns and travels in space and flat outlines no longer agree with the volume. The silhouette gate (IoU 0.92, Hausdorff two features) holds in the default pose `standing` at all four scales. `body` shapes were tried and dropped: `🧪️tests/🧊️catalog-silhouette` then gates every named pose and wants the asset in its `everyPose` fixture list.
- Motion: each clip is a set of keyframe tracks (hip path, pelvis pitch, yaw and roll, trunk, both feet, both hands) in seconds, metres and degrees. Tracks are interpolated with a monotone cubic, the hip in a flight is the parabola of the flight time, and the joint angles of every key are solved on the rig with analytic knee and elbow placement. Keys are refined where a joint turns more than 22 degrees between two keys. All clips use `rootMotion: none` and `ground: authored`.
- Structure model: quasi-static (the same choice as the tennis and basketball players). With `inertial` the check reports a horizontal force residual wherever the authored hip acceleration exceeds the sole friction, which keyframed motion cannot guarantee.

## Coordinates and the court point

The rig root is the fixed bone `court`: the floor point under the hip at t = 0, x forward (the facing at t = 0), y up, z to the player's left. The hip moves on four joints: `hip-lift` (up), `hip-shift` (forward), `hip-side` (left) and `hip-yaw` (facing, left positive, offset `abductionDeg`). So a clip carries its own travel and every jump, and planted feet stay where they land. The simulator keeps the `court` point still for the length of a clip and places it at `contact point - forward reach` of the table below. For the next clip it moves the court point by the "hip at end" column.

## Bones (31)

`court`, `hip-lift`, `hip-shift`, `hip-turn`, `hip-side`, `hip-yaw`, `pelvis`, `torso`, `chest`, `neck`, `head`, `clavicle-l`, `upper-arm-l`, `forearm-l`, `hand-l`, `fingers-l`, `ilium-l`, `thigh-l`, `shank-l`, `foot-l`, `toe-l`, `clavicle-r`, `upper-arm-r`, `forearm-r`, `hand-r`, `fingers-r`, `ilium-r`, `thigh-r`, `shank-r`, `foot-r`, `toe-r`.

## Ball contact anchors

Every ball anchor is the **centre of a ball of 0.105 m radius touching the limb**, so the simulator puts the ball centre on the anchor at the contact time. All are of kind `attachment`.

| Anchor | Bone | Used by |
|---|---|---|
| `contact-hitting-hand` | `hand-r` | spike, tip, all four serves (contact), jump serve (toss) |
| `contact-off-hand` | `hand-l` | toss of the float, topspin and jump float serves |
| `contact-hands` | `hand-r` | overhand set, back set, block |
| `contact-platform` | `forearm-r` | forearm pass, bump set, dig, sprawl |

`contact-hands` and `contact-platform` sit on the right limb only (an anchor has one bone): the ball centre in a two-hand set, and the ball centre on the platform midway between the forearms. In the block the ball of `contact-hands` is in front of the right palm, 0.10 m right of the midline. Clip events mark each contact: `contact-on` and `contact-off` with `target` set to the anchor id. Floor anchors: `contact-l/r` and `heel-l/r` (feet, from the jogger), `knee-l/r` (knee pads, not used by a clip span) and `hand-floor-l/r` (sprawl).

## Clip contract (measured from the saved asset)

Times in seconds from the start of the clip. "Forward", "Height" and "Left" are the position of the contact anchor at the contact time relative to the court point. These numbers differ from `🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/📋️clips/🟦️.ts`, which should be derived from this table: the clips here contain the whole approach with planted feet (for example `approach-spike` 2.5 s with take-off at 1.12 s, not 1.2 s with take-off at 0.6 s), `shuffle-step` is 1.0 s (left then right), `celebrate` is a 1.6 s loop, and the contact heights come from the 1.92 m body, not from fractions of 1.85 m. Only `ready-stance` (2.4 s loop) matches. Clips of the contract that this asset does not have: `side-switch-walk`, `sky-ball-serve`, `sand-dive`, `cut-shot`, `roll-shot`, `hand-signal` (beach).

| Clip | Duration s | Loop | Keys | Release s (anchor) | Take-off s | Landing s | Ball contact s (on to off) | Contact anchor | Forward m | Height m | Left m | Hip at end (forward, left) m |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `ready-stance` | 2.4 | yes | 6 | – | – | – | – | – | – | – | – | 0.00, 0.00 |
| `shuffle-step` | 1 | yes | 20 | – | – | – | – | – | – | – | – | 0.00, 0.00 |
| `approach-spike` | 2.5 | no | 77 | – | 1.12 | 1.94 | 1.52 to 1.532 | `contact-hitting-hand` | 2.81 | 3.09 | 0.00 | 2.80, 0.03 |
| `block-jump` | 1.8 | no | 44 | – | 0.5 | 1.2 | 0.85 to 0.865 | `contact-hands` | 0.63 | 2.75 | -0.10 | 0.02, 0.00 |
| `float-serve` | 2.2 | no | 46 | 0.92 (`contact-off-hand`) | – | – | 1.34 to 1.35 | `contact-hitting-hand` | 0.70 | 2.18 | -0.19 | 0.28, 0.02 |
| `topspin-serve` | 2.5 | no | 58 | 0.8 (`contact-off-hand`) | – | – | 1.79 to 1.802 | `contact-hitting-hand` | 0.69 | 2.25 | -0.25 | 0.62, 0.03 |
| `jump-serve` | 3.2 | no | 96 | 0.75 (`contact-hitting-hand`) | 1.53 | 2.35 | 2.01 to 2.022 | `contact-hitting-hand` | 3.31 | 3.09 | -0.22 | 3.78, 0.03 |
| `jump-float-serve` | 2.6 | no | 73 | 0.85 (`contact-off-hand`) | 1.27 | 1.79 | 1.52 to 1.53 | `contact-hitting-hand` | 2.42 | 2.55 | -0.16 | 2.32, 0.02 |
| `overhand-set` | 1.3 | no | 33 | – | – | – | 0.5 to 0.57 | `contact-hands` | 0.25 | 1.82 | -0.04 | 0.05, 0.00 |
| `back-set` | 1.3 | no | 33 | – | – | – | 0.5 to 0.57 | `contact-hands` | 0.27 | 1.82 | -0.04 | 0.05, 0.00 |
| `bump-set` | 1.4 | no | 26 | – | – | – | 0.55 to 0.565 | `contact-platform` | 0.65 | 1.22 | -0.01 | 0.04, 0.00 |
| `forearm-pass` | 1.4 | no | 28 | – | – | – | 0.5 to 0.515 | `contact-platform` | 0.68 | 0.93 | 0.02 | 0.00, 0.00 |
| `dig` | 1.5 | no | 31 | – | – | – | 0.34 to 0.355 | `contact-platform` | 0.93 | 0.51 | -0.70 | 0.00, 0.00 |
| `sprawl` | 2.2 | no | 48 | – | – | – | 0.5 to 0.515 | `contact-platform` | 1.65 | 0.48 | 0.00 | 1.10, 0.00 |
| `tip` | 2 | no | 67 | – | 0.66 | 1.4 | 1.02 to 1.08 | `contact-hitting-hand` | 1.13 | 2.89 | -0.17 | 1.03, 0.02 |
| `celebrate` | 1.6 | yes | 44 | – | 0.42 | 0.74 | – | – | – | – | – | 0.00, 0.00 |

## Motion quality (measured at 120 Hz on the saved clips)

| Clip | Planted foot slide mm | Below floor mm | Hand off target mm (worst key) | Peak hand speed m/s |
|---|---|---|---|---|
| `ready-stance` | 0 | 0 | 1 | 0 |
| `shuffle-step` | 9 | 2 | 0 | 1.4 |
| `approach-spike` | 14 | 12 | 122 | 16 |
| `block-jump` | 5 | 5 | 30 | 6.8 |
| `float-serve` | 2 | 1 | 49 | 7.8 |
| `topspin-serve` | 4 | 2 | 204 | 18.3 |
| `jump-serve` | 10 | 12 | 108 | 16.4 |
| `jump-float-serve` | 10 | 8 | 77 | 12.9 |
| `overhand-set` | 2 | 4 | 64 | 6.5 |
| `back-set` | 2 | 4 | 105 | 13.3 |
| `bump-set` | 10 | 10 | 77 | 2.6 |
| `forearm-pass` | 1 | 1 | 62 | 2.6 |
| `dig` | 11 | 23 | 83 | 5.4 |
| `sprawl` | 33 | 45 | 50 | 3.8 |
| `tip` | 10 | 11 | 112 | 14 |
| `celebrate` | 2 | 4 | 133 | 14.7 |

## All anchors

| Anchor | Bone | Kind | x, y, z m (bone frame) | Meaning |
|---|---|---|---|---|
| `contact-l` | `foot-l` | contact | 0.142, -0.087, 0.000 | Left sole |
| `contact-r` | `foot-r` | contact | 0.142, -0.087, 0.000 | Right sole |
| `heel-l` | `foot-l` | contact | -0.033, -0.087, 0.000 | Left heel |
| `heel-r` | `foot-r` | contact | -0.033, -0.087, 0.000 | Right heel |
| `mouth` | `head` | emitter | -0.045, -0.122, 0.000 | Mouth and nose |
| `grip-l` | `hand-l` | attachment | 0.082, 0.000, 0.000 | Left grip |
| `grip-r` | `hand-r` | attachment | 0.082, 0.000, 0.000 | Right grip |
| `lumbar` | `torso` | load | 0.000, 0.000, 0.000 | Lumbar joint L5/S1 |
| `nostrils` | `head` | emitter | -0.015, -0.135, 0.000 | Nostrils |
| `crown` | `head` | emitter | 0.167, -0.017, 0.000 | Crown of the head (plume source) |
| `knee-l` | `shank-l` | contact | 0.000, 0.079, 0.000 | Knee pad on the floor, left |
| `hand-floor-l` | `hand-l` | contact | 0.032, 0.000, -0.016 | Heel of the hand on the floor, left |
| `knee-r` | `shank-r` | contact | 0.000, 0.079, 0.000 | Knee pad on the floor, right |
| `hand-floor-r` | `hand-r` | contact | 0.032, 0.000, 0.016 | Heel of the hand on the floor, right |
| `contact-hitting-hand` | `hand-r` | attachment | 0.082, 0.000, 0.121 | Ball contact of the hitting (right) hand: centre of a ball on the palm |
| `contact-off-hand` | `hand-l` | attachment | 0.082, 0.000, -0.121 | Ball contact of the left hand (toss): centre of a ball on the palm |
| `contact-hands` | `hand-r` | attachment | 0.116, 0.000, 0.128 | Ball contact of both hands (set, block): centre of a ball in the fingers |
| `contact-platform` | `forearm-r` | attachment | 0.200, 0.048, 0.145 | Ball contact of the forearm platform: centre of a ball on both forearms |

## Biomechanical notes per clip

- `approach-spike`: left, right, left. First step lands at 0.40 s, a low hop of 0.14 s before the right heel plants at 0.80 s, left foot closes at 0.94 s, take-off at 1.12 s (1.02 s after the first step starts), flight 0.82 s (0.82 m rise), contact at 1.52 s near the apex, landing at 1.94 s. Ball centre 3.09 m above the floor, fingertips about 3.2 m. This is below the 3.3 m the brief names: the standing reach of this figure is 2.43 m.
- `block-jump`: take-off 0.50 s, flight 0.70 s (0.60 m rise), hands pressed forward at the apex 0.85 s, ball centre 2.75 m.
- `float-serve`: release 0.92 s, contact 1.34 s with a firm wrist, the hand stops 0.1 m behind the contact point and holds until 1.65 s.
- `topspin-serve`: release 0.80 s, arch and draw, contact 1.79 s, wrist snap, right foot steps through.
- `jump-serve`: toss from the hitting hand at 0.75 s, take-off 1.53 s, contact 2.01 s (0.07 s after the apex), landing 1.1 m further at 2.35 s.
- `jump-float-serve`: release 0.85 s, take-off 1.27 s, contact 1.52 s at the apex of a 0.33 m rise, no follow-through.
- `overhand-set` and `back-set`: ball in the fingers from 0.50 to 0.57 s (0.07 s), then extension to 0.75 s.
- `bump-set`, `forearm-pass`: contact 0.55 s and 0.50 s. In the pass the arms slope 41 degrees below the horizontal and the hips rise 0.12 m through the contact.
- `dig`: lunge to the right, contact 0.34 s, arms give 0.06 m.
- `sprawl`: 1.1 m lunge with the left foot, contact 0.50 s, both hands on the floor from 0.75 to 1.10 s. It is a deep lunge onto the hands, not a slide onto the chest: the prone slide broke the leg solve and was cut.
- `tip`: two-step plant, take-off 0.66 s, finger push from 1.02 to 1.08 s.
- `celebrate`: hop of 0.13 m (0.42 to 0.74 s), both fists up, fist pump.

## Named poses (8)

`ready-stance`, `spike-contact`, `block-apex`, `float-serve-contact`, `set-contact`, `pass-contact`, `dig-contact`, `standing` (default pose). The other poses are key poses of the clips (`key: true`).

## Known limits

- Timings follow the FIVB coaches manual and the cited kinematic studies as authored estimates. They are not motion capture.
- Between keys the engine interpolates joint angles, so planted feet drift by the amounts in the quality table (worst: sprawl). Hands miss their design target by up to the listed distance at the worst key; the contact instants themselves are keyed exactly.
- `topspin-serve`: the right arm whips at about 18 m/s around 2.35 s during the recovery, after the contact. It is a solver branch change, visible as a quick arm movement.
- The ball is not part of the asset.
- No style renditions besides `realistic`: no catalog-wide test asks for them.

## Validation (2026-11-30)

- `repo tools exec bun -- …/🗂️catalog/🩺️check/🟦️.ts --asset volleyball-player`: ✓, all four scales suitable under `office-laser`.
- Vitest `asset-validation`, `schema-conformance`, `tag-titles`, `asset-power`, `valid-range-coverage` over the whole catalog: 5 files, 188 tests passed.
- Silhouette gate of `🧪️tests/🧊️catalog-silhouette` for this asset alone (the `guard.ts` of the human wave, same `measureAsset`): pass at 1:50, 1:100, 1:200 and 1:500 (worst Hausdorff 14 mm of 15 mm at 1:50, IoU at least 0.979).
- Not finished: the catalog-wide vitest run of `catalog-silhouette`, `multiview-coverage` and `style-scales` was stopped after 30 minutes without a result (it walks all 381 assets on a shared machine). Run it once overnight.
- Looked at: side, front and plan sheets of `standing`, `ready-stance`, `pass-contact` and `spike-contact` at 1:50 and 1:100, and stick-figure strips of the spike, tip, topspin serve, forearm pass and sprawl.
