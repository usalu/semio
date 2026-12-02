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

