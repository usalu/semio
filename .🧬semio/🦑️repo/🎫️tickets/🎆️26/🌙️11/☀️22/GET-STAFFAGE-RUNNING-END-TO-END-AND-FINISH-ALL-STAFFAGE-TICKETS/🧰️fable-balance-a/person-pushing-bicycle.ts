/** 🚲️ The hand re-key of the clip `push-walk` of the person beside the bicycle, as a trial copy and never a write of the catalog: `bun person-pushing-bicycle.ts <catalog file> <out file>`.
 *
 * What was wrong: every stride had ten key poses 0.09 s apart, each posed on its own. Between two poses the joint angles of a leg are interpolated, not the place of its foot, so in double support the two planted feet disagreed about where the frame is and the planted root crossed from one foot to the other within one key step: 11 kN at every key 0.09 s after a heel strike, 160 N between the keys. Heel and sole of a foot were in contact together from the heel strike, the foot landing flat. The loop had 21 strides because 21 strides of 1.03 m are ten turns of the wheels.
 *
 * What is keyed now, with the numbers of `STRIDE`: one stride is half a turn of the wheels (1.081366 m in 0.96 s, 1.13 m/s, 125 steps per minute), so the loop closes after two strides and one turn (1.92 s) and the closing key carries that turn. Every stride has 80 keys 0.012 s apart. The ten named key poses stay the keys of their instants and are posed anew; the keys between them state every moved joint. The frame rolls at constant speed. The pelvis rides on it with the numbers of `PELVIS`: 12 mm rise and fall about a height 6 mm under the mean of the poses (highest in mid-stance; with the pelvis at the old height and the heel 36° up the trailing leg was stretched to 7° at the knee when it left the ground and whipped forward with 590 N at the thigh, more than the sole holds) and 12 mm ahead and behind (fastest in double support, so the trunk gives way while a leg swings forward and the stance foot is asked for less friction than it has); the arms are solved so that both grips stay where the poses had them on the bar. The legs are solved to planted feet: heel strike 8° toe-up, flat, heel-off, push-off over the ball to toe-off with the heel 45° up, swing with 25 mm lift on a minimum-jerk path; heel and ball are in contact together only while the foot is flat. Trunk, head and the turn of the arms out of the plane keep what the poses and the clip showed.
 * @see ./walk.ts — the step */
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { measure, round, type Stride } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { keyOffsets, place, posed, state, type Offsets } from "./ik.ts";
import { readBase, writeSpliced } from "./splice.ts";
import { placeLegs, strideMarks, type WalkLeg } from "./walk.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const ID = "push-walk";
const clip = asset.clips.find((c: any) => c.id === ID);
const was = base.doc.asset.clips.find((c: any) => c.id === ID);
const WAS = { strideS: 0.9, strides: 21, turns: 10 };
const [STRIDES, COUNT, D] = [2, Number(process.env.KEYS ?? 80), 0.96];
const TURN_M = was.advanceM / WAS.turns;
const poseOf = (id: string) => asset.poses.find((p: any) => p.id === id);
const named = new Map<number, string>(was.keys.filter((key: any) => key.t < WAS.strideS - 1e-9).map((key: any) => [Math.round((key.t / WAS.strideS) * COUNT), key.pose]));
const first = named.get(0)!;
const LEGS: readonly [WalkLeg, WalkLeg] = [
  { thigh: "thigh-l", shank: "shank-l", foot: "foot-l", toe: "toe-l", heel: "heel-l", ball: "contact-l", phaseS: 0 },
  { thigh: "thigh-r", shank: "shank-r", foot: "foot-r", toe: "toe-r", heel: "heel-r", ball: "contact-r", phaseS: D / 2 },
];
const struck = posed(asset, keyOffsets(asset, was.keys[0])).anchor("heel-l");
const STRIDE: Stride = { durationS: D, strideM: round(TURN_M / STRIDES, 9), leadM: round(struck.x + Number(process.env.LEAD_M ?? 0.03), 6), flatS: 0.096, riseS: 0.312, toeOffS: 0.54, strikeDeg: 8, pushDeg: Number(process.env.PUSH_DEG ?? 45), clearanceM: 0.025, toeHoldS: 0.192 };
const [BALL_ON_S, HEEL_OFF_S] = [0.12, 0.288];
const PELVIS = { liftM: Number(process.env.LIFT_M ?? -0.035), bobM: 0.012, highS: 0.288, swayM: Number(process.env.SWAY_M ?? 0.012), fastS: 0.048 };
const turn = (t: number, zeroS: number): number => (4 * Math.PI * (t - zeroS)) / D;
const lift = (t: number): number => round(PELVIS.liftM + PELVIS.bobM * Math.cos(turn(t, PELVIS.highS)), 6);
const shift = (t: number): number => round(PELVIS.swayM * (Math.sin(turn(t, PELVIS.fastS)) - Math.sin(turn(0, PELVIS.fastS))), 6);
const ARMS = [
  { bones: ["upper-arm-l", "forearm-l"], grip: "grip-l" },
  { bones: ["upper-arm-r", "forearm-r"], grip: "grip-r" },
].map((arm) => {
  const places = was.keys.slice(0, 10).map((key: any) => posed(asset, keyOffsets(asset, key)).anchor(arm.grip));
  const mean = { x: places.reduce((sum: number, at: any) => sum + at.x, 0) / places.length, y: places.reduce((sum: number, at: any) => sum + at.y, 0) / places.length };
  console.log(`${arm.grip} as posed: ${mean.x.toFixed(5)} m ahead of the frame origin and ${mean.y.toFixed(5)} m above it, within ${(Math.max(...places.map((at: any) => Math.hypot(at.x - mean.x, at.y - mean.y))) * 1000).toFixed(3)} mm over the ten poses`);
  return { ...arm, at: mean };
});
console.log(`as posed at the left heel strike: heel ${struck.x.toFixed(4)} m ahead of the frame origin, ${struck.y.toFixed(4)} m above it; stride ${STRIDE.strideM} m, lead ${STRIDE.leadM} m`);
const MOVED = [...LEGS.flatMap((leg) => [leg.thigh, leg.shank, leg.foot, leg.toe]), ...ARMS.flatMap((arm) => arm.bones), "walk-lift", "walk-shift"];
const WHEELS = ["wheel-f", "wheel-r"];
const poses = [...named.values()];
const carried = asset.rig.bones.map((bone: any) => bone.id).filter((bone: string) => !MOVED.includes(bone) && !WHEELS.includes(bone) && new Set(poses.map((pose) => JSON.stringify(poseOf(pose).bones[bone] ?? {}))).size > 1);
console.log(`carried through the keys between the named poses as the clip showed them: ${carried.join(", ") || "nothing"}`);
let legs: Offsets = {};
let current = first;
const turned = (t: number) => Object.fromEntries(WHEELS.map((wheel) => [wheel, { angleDeg: round((-360 * t) / (STRIDES * D)) }]));
clip.durationS = STRIDES * D;
clip.keys = Array.from({ length: STRIDES * COUNT }, (_, k) => {
  const t = round((k * D) / COUNT, 5);
  const shown = sampleClip(base.doc.asset, was, ((k % COUNT) * WAS.strideS) / COUNT).offsets as Offsets;
  let offsets: Offsets = { ...shown, ...legs, "walk-lift": { dy: lift(t % D) }, "walk-shift": { dx: shift(t % D) } };
  for (const arm of ARMS) offsets = place(asset, offsets, arm.bones, (body) => [body.anchor(arm.grip).x - arm.at.x, body.anchor(arm.grip).y - arm.at.y], `${arm.grip} at ${t}`);
  offsets = placeLegs(asset, offsets, LEGS, STRIDE, t, (at) => ({ x: at.x - (STRIDE.strideM * t) / D, y: at.y }));
  legs = Object.fromEntries(LEGS.flatMap((leg) => [leg.thigh, leg.shank, leg.foot, leg.toe]).map((bone) => [bone, offsets[bone]!]));
  const pose = named.get(k % COUNT);
  if (pose !== undefined) {
    current = pose;
    if (k < COUNT) for (const bone of MOVED) poseOf(pose).bones[bone] = bone.startsWith("walk-") ? offsets[bone] : { ...poseOf(pose).bones[bone], angleDeg: offsets[bone]!.angleDeg };
    return { t, pose, ease: "smooth", bones: turned(t) };
  }
  const key = { t, pose: current, ease: "smooth", bones: {} as Record<string, unknown> };
  state(asset, key, offsets, [...carried, ...MOVED]);
  Object.assign(key.bones, turned(t));
  return key;
});
clip.keys.push({ t: clip.durationS, pose: first, ease: "smooth", bones: turned(clip.durationS) });
const marks = Array.from({ length: STRIDES }, (_, n) => strideMarks(LEGS, STRIDE, BALL_ON_S, HEEL_OFF_S, n * D, n > 0, n === STRIDES - 1));
clip.contacts = marks.flatMap((mark) => mark.contacts);
const template = (list: any[], n: number, per: number) => list.slice(0, per).map((item) => structuredClone(item));
clip.phases = marks.flatMap(({ times: T }, n) => {
  const spans = [[T.strike, T.trailOff], [T.trailOff, T.trailStrike], [T.trailStrike, T.leadOff], [T.leadOff, T.end]];
  return template(was.phases, n, 4).map((phase, i) => ({ ...phase, id: phase.id.replace(/-1$/, `-${n + 1}`), fromS: spans[i]![0], toS: spans[i]![1] }));
});
clip.events = marks.flatMap(({ times: T }, n) => {
  const at: Record<string, number> = { "heel-l": T.strike!, "heel-r": T.trailStrike!, "contact-r": T.trailOff!, "contact-l": T.leadOff! };
  return template(was.events, n, 4).map((event) => ({ ...event, t: at[event.target]! }));
});
clip.tracks = clip.tracks.map((track: any) => ({ ...track, keys: track.keys.map((key: any) => ({ ...key, t: key.t === was.durationS ? clip.durationS : key.t })) }));
clip.description = {
  en: "Two strides of a steady walk at 1.1 m/s beside the bicycle, hands on the bar: heel strike, flat foot, heel-off and push-off over the ball, the planted feet carry the figure forward without sliding and the wheels roll without slip, one turn per loop.",
  de: "Zwei Doppelschritte gleichmäßigen Gehens mit 1,1 m/s neben dem Fahrrad, Hände am Lenker: Fersenkontakt, flacher Fuß, Fersenablösung und Abdruck über den Ballen, die aufgesetzten Füße tragen die Figur ohne Gleiten voran und die Räder rollen ohne Schlupf, eine Umdrehung je Schleife.",
};
clip.advanceM = round(TURN_M, 9);
clip.advanceM = round(measure(asset, ID).advanceM, 9);
const result = measure(asset, ID, ["shank-l", "shank-r", "thigh-l", "foot-l", "toe-l", "upper-arm-l", "forearm-l", "upper-arm-r", "forearm-r"]);
writeSpliced(base, asset, out, { clips: [ID], poses });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
