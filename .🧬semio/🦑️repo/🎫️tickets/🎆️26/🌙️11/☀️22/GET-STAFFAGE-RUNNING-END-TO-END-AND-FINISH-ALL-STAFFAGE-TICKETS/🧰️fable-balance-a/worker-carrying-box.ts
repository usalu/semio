/** 📦️ The hand re-key of the worker's clip `carry-walk`, as a trial copy and never a write of the catalog: `bun worker-carrying-box.ts <catalog file> <out file>`.
 *
 * What was wrong: the cycle had ten key poses 0.11 s apart, each posed on its own. Between two poses the joint angles of a leg are interpolated, not the place of its foot, so in double support the two planted feet disagreed about where the pelvis is and the planted root crossed from one foot to the other within one key step: up to 33 kN at the key of 0.11 s, 0.8 kN between the keys. Heel and sole of a foot were in contact together from the heel strike, the foot landing flat.
 *
 * What is keyed now, with the numbers of `STRIDE` and `PELVIS`: 80 keys 0.01375 s apart. The ten named key poses stay the keys of their instants and are posed anew; the keys between them state every moved joint. The legs are solved from one smooth pelvis path (13 mm rise and fall, highest in mid-stance; 12 mm ahead and behind its mean, fastest in double support) to planted feet: heel strike 8° toe-up, flat, heel-off, push-off over the ball to toe-off, swing with 25 mm lift on a minimum-jerk path; heel and ball are in contact together only while the foot is flat. Trunk, head, arms and the carton keep what the poses and the clip showed: the carton rides with the trunk. Cadence (1.1 s), stride and speed are the old ones.
 * @see ./walk.ts — the step */
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { measure, round, type Stride } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { keyOffsets, state, type Offsets } from "./ik.ts";
import { readBase, writeSpliced } from "./splice.ts";
import { placeLegs, strideMarks, type WalkLeg } from "./walk.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const ID = "carry-walk";
const clip = asset.clips.find((c: any) => c.id === ID);
const was = base.doc.asset.clips.find((c: any) => c.id === ID);
const D = clip.durationS;
const COUNT = Number(process.env.KEYS ?? 80);
const STRIDE: Stride = { durationS: D, strideM: was.advanceM, leadM: Number(process.env.LEAD_M ?? 0.2), flatS: 0.11, riseS: 0.3575, toeOffS: Number(process.env.TOE_OFF_S ?? 0.61), strikeDeg: 8, pushDeg: Number(process.env.PUSH_DEG ?? 40), clearanceM: 0.025, toeHoldS: 0.22 };
const [BALL_ON_S, HEEL_OFF_S] = [0.1375, 0.33];
const PELVIS = { meanM: 0.9109, bobM: 0.0129, highS: 0.275, swayM: 0.012, fastS: 0.055 };
const turn = (t: number, zeroS: number): number => (4 * Math.PI * (t - zeroS)) / D;
const pelvis = (t: number) => ({ x: (STRIDE.strideM * t) / D + PELVIS.swayM * (Math.sin(turn(t, PELVIS.fastS)) - Math.sin(turn(0, PELVIS.fastS))), y: PELVIS.meanM + PELVIS.bobM * Math.cos(turn(t, PELVIS.highS)) });
const LEGS: readonly [WalkLeg, WalkLeg] = [
  { thigh: "thigh-l", shank: "shank-l", foot: "foot-l", toe: "toe-l", heel: "heel-l", ball: "contact-l", phaseS: 0 },
  { thigh: "thigh-r", shank: "shank-r", foot: "foot-r", toe: "toe-r", heel: "heel-r", ball: "contact-r", phaseS: D / 2 },
];
const MOVED = LEGS.flatMap((leg) => [leg.thigh, leg.shank, leg.foot, leg.toe]);
const named = new Map<number, string>(was.keys.map((key: any) => [round(key.t, 5), key.pose]));
const poseOf = (id: string) => asset.poses.find((p: any) => p.id === id);
const poses = [...named.values()];
const carried = asset.rig.bones.map((bone: any) => bone.id).filter((bone: string) => !MOVED.includes(bone) && new Set(poses.map((pose) => JSON.stringify(poseOf(pose).bones[bone] ?? {}))).size > 1);
console.log(`carried through the keys between the named poses as the clip showed them: ${carried.join(", ") || "nothing"}`);
let legs: Offsets = {};
let current = was.keys[0].pose;
clip.keys = Array.from({ length: COUNT }, (_, k) => {
  const t = round((k * D) / COUNT, 5);
  const root = pelvis(t);
  const shown = sampleClip(base.doc.asset, was, t).offsets as Offsets;
  const offsets = placeLegs(asset, { ...shown, ...legs }, LEGS, STRIDE, t, (at) => ({ x: at.x - root.x, y: at.y - root.y }));
  legs = Object.fromEntries(MOVED.map((bone) => [bone, offsets[bone]!]));
  const pose = named.get(t);
  if (pose !== undefined) {
    current = pose;
    for (const bone of MOVED) poseOf(pose).bones[bone] = { ...poseOf(pose).bones[bone], angleDeg: offsets[bone]!.angleDeg };
    return { t, pose, ease: "smooth" };
  }
  const key = { t, pose: current, ease: "smooth", bones: {} };
  state(asset, key, offsets, [...carried, ...MOVED]);
  return key;
});
const marks = strideMarks(LEGS, STRIDE, BALL_ON_S, HEEL_OFF_S, 0, false, true);
clip.contacts = marks.contacts;
const T = marks.times;
const movedTo: Record<string, number> = { "0.11": T.trailOff!, "0.66": T.leadOff! };
const at = (t: number): number => movedTo[String(round(t, 5))] ?? t;
clip.phases = clip.phases.map((phase: any) => ({ ...phase, fromS: at(phase.fromS), toS: at(phase.toS) }));
clip.events = clip.events.map((event: any) => ({ ...event, t: at(event.t) }));
clip.advanceM = round(measure(asset, ID).advanceM, 9);
const result = measure(asset, ID, ["shank-l", "shank-r", "thigh-l", "foot-l", "toe-l"]);
if (keyOffsets(asset, clip.keys[0])["thigh-l"]!.angleDeg === undefined) throw new Error("the first pose lost its legs");
writeSpliced(base, asset, out, { clips: [ID], poses });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
