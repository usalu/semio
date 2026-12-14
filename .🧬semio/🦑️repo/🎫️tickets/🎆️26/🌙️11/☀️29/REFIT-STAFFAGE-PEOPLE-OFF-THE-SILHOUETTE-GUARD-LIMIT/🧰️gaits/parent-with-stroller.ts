/** 👶️ The hand re-key of the parent's clip `push-walk`, as a trial copy and never a write of the catalog: `bun parent-with-stroller.ts <catalog file> <out file>`.
 *
 * What was wrong: the cycle had ten key poses 0.09 s apart, posed one by one. Between two poses the joint angles of a leg are interpolated, not the place of its foot, so the two planted feet of a double support disagreed by centimetres about where the pelvis is, and the planted root crossed from one foot to the other within 0.09 s: 1.1 to 2.0 kN of inertia against about 300 N of friction. Both anchors of a foot were in contact from its heel strike, the foot landed flat, and the last key repeated the first with unturned wheels, so the wheels spun back a whole turn in the last 0.09 s.
 *
 * What is keyed now, with the numbers of `STRIDE`, `pelvisY` and `GRIP`: 80 keys 0.01125 s apart and a closing key that carries one turn of the rear and two of the front wheels. The ten named key poses stay the keys of their instants and are posed anew; the keys between them state every moved joint. One stride is the circumference of the rear wheel (1.000283 m in 0.9 s, 1.11 m/s), so the wheels roll without slip. Each foot strikes on its heel (8° toe-up), is flat from 0.09 to 0.2925 s, pushes off over its ball (36° heel-up) to 0.5 s (double support 0.05 s, so the swing has 0.4 s and asks the stance foot for less friction than it has) and swings with 25 mm lift of the ball; heel and ball are in contact together only while the foot is exactly flat. Both arms hold the push bar 1 m above the ground at a fixed distance ahead of the pelvis, so the stroller rolls level at the speed of the walk while the pelvis rises and falls 12 mm and runs 12 mm ahead and behind its mean. Trunk, head and hood keep the values of the named poses and, between them, what the clip showed.
 * @see ./gait.ts — the tools */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { bodyOf, footing, legAngles, measure, read, round, solve, writeTrial, type Angles, type Leg, type Stride } from "./gait.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = read(file);
const asset = structuredClone(base.doc.asset);
const clip = asset.clips.find((c: any) => c.id === "push-walk");
const REAR_WHEEL_M = 0.1592;
const STRIDE: Stride = { durationS: 0.9, strideM: round(2 * Math.PI * REAR_WHEEL_M, 6), leadM: 0.14, flatS: 0.09, riseS: 0.2925, toeOffS: 0.5, strikeDeg: 8, pushDeg: 36, clearanceM: 0.025, toeHoldS: 0.18 };
const [STEP_S, BALL_ON_S, HEEL_OFF_S] = [0.01125, 0.1125, 0.27];
const SWAY_M = 0.012;
const sway = (timeS: number): number => SWAY_M * (Math.sin((4 * Math.PI * (timeS - 0.045)) / STRIDE.durationS) - Math.sin((4 * Math.PI * -0.045) / STRIDE.durationS));
const pelvisY = (timeS: number): number => 0.893 + 0.012 * Math.cos((4 * Math.PI * (timeS - 0.27)) / STRIDE.durationS);
const GRIP = { aheadM: 0.5, heightM: 1, handDeg: -4 };
const LEGS: readonly (Leg & { readonly phaseS: number })[] = [
  { thigh: "thigh-l", shank: "shank-l", foot: "foot-l", toe: "toe-l", heel: "heel-l", ball: "contact-l", phaseS: 0 },
  { thigh: "thigh-r", shank: "shank-r", foot: "foot-r", toe: "toe-r", heel: "heel-r", ball: "contact-r", phaseS: STRIDE.durationS / 2 },
];
const named = new Map<number, string>(clip.keys.slice(0, -1).map((key: any) => [round(key.t, 5), key.pose]));
const first = named.get(0)!;
const body = bodyOf(asset, first);
const anchorOf = (id: string) => asset.anchors.find((a: any) => a.id === id);
const heelToBall = { x: anchorOf("contact-l").x - anchorOf("heel-l").x, y: anchorOf("contact-l").y - anchorOf("heel-l").y };
const flatDeg = (-Math.atan2(heelToBall.y, heelToBall.x) * 180) / Math.PI;
const poseOf = (id: string) => asset.poses.find((p: any) => p.id === id);
const posed = body.anchor(body.base, "heel-l");
const grip = body.origin(body.base, "stroller");
console.log(`as posed at the left heel strike: heel ${posed.x.toFixed(4)} m ahead of the root and ${(-posed.y).toFixed(4)} m under it, grip ${grip.x.toFixed(4)} m ahead and ${(grip.y - posed.y).toFixed(4)} m above the ground, stroller at ${body.angleDeg(body.base, "stroller").toFixed(3)}°, foot at ${body.angleDeg(body.base, "foot-l").toFixed(3)}° (flat ${flatDeg.toFixed(3)}°)`);
let legs: Angles[] = LEGS.map((leg) => ({ [leg.thigh]: body.base[leg.thigh]!, [leg.shank]: Math.min(body.base[leg.shank]!, -10), [leg.foot]: body.base[leg.foot]! }));
let arm: Angles = { "upper-arm-r": body.base["upper-arm-r"]!, "forearm-r": body.base["forearm-r"]!, stroller: body.base.stroller! };
const was = structuredClone(clip);
const MOVED = new Set([...LEGS.flatMap((leg) => [leg.thigh, leg.shank, leg.foot, leg.toe]), "upper-arm-l", "forearm-l", "hand-l", "upper-arm-r", "forearm-r", "hand-r", "stroller", "wheel-rear", "wheel-front"]);
const carried = Object.keys(poseOf(first).bones).filter((bone) => !MOVED.has(bone) && new Set([...named.values()].map((pose) => poseOf(pose).bones[bone]?.angleDeg)).size > 1);
console.log(`carried through the keys between the named poses as the clip showed them: ${carried.join(", ") || "nothing"}`);
const keys: any[] = [];
let current = first;
const count = Math.round(STRIDE.durationS / STEP_S);
for (let k = 0; k < count; k++) {
  const t = round(k * STEP_S, 5);
  const root = { x: (STRIDE.strideM * t) / STRIDE.durationS + sway(t), y: pelvisY(t) };
  const angles: Angles = {};
  legs = LEGS.map((leg, i) => {
    const solved = legAngles(body, leg, footing(STRIDE, leg.phaseS, t, flatDeg, heelToBall), root, legs[i]!);
    for (const bone of [leg.thigh, leg.shank, leg.foot, leg.toe]) angles[bone] = solved[bone]!;
    return { [leg.thigh]: solved[leg.thigh]!, [leg.shank]: solved[leg.shank]!, [leg.foot]: solved[leg.foot]! };
  });
  arm = solve(["upper-arm-r", "forearm-r", "stroller"], arm, (a) => {
    const posed = { ...a, "hand-r": GRIP.handDeg };
    const at = body.origin(posed, "stroller");
    return [at.x - (GRIP.aheadM - sway(t)), at.y - (GRIP.heightM - root.y), (body.angleDeg(posed, "stroller") * Math.PI) / 180 / 5];
  }, `grip at ${t}`);
  for (const side of ["l", "r"]) {
    angles[`upper-arm-${side}`] = round(arm["upper-arm-r"]!);
    angles[`forearm-${side}`] = round(arm["forearm-r"]!);
    angles[`hand-${side}`] = GRIP.handDeg;
  }
  angles.stroller = round(arm.stroller!);
  angles["wheel-rear"] = round((-360 * k) / count);
  angles["wheel-front"] = round((-720 * k) / count);
  const pose = named.get(t);
  if (pose !== undefined) {
    current = pose;
    const posed = poseOf(pose);
    for (const [bone, deg] of Object.entries(angles)) posed.bones[bone] = { ...posed.bones[bone], angleDeg: deg };
    keys.push({ t, pose, ease: "smooth" });
  } else keys.push({ t, pose: current, ease: "smooth", bones: { ...Object.fromEntries(carried.map((bone) => [bone, { angleDeg: round(sampleClip(base.doc.asset, was, t).offsets[bone]!.angleDeg, 4) }])), ...Object.fromEntries(Object.entries(angles).map(([bone, deg]) => [bone, { angleDeg: deg }])) } });
}
keys.push({ t: STRIDE.durationS, pose: first, ease: "smooth", bones: { "wheel-rear": { angleDeg: -360 }, "wheel-front": { angleDeg: -720 } } });
clip.keys = keys;
const half = STRIDE.durationS / 2;
clip.contacts = [
  { anchor: "heel-l", fromS: 0, toS: HEEL_OFF_S },
  { anchor: "contact-l", fromS: BALL_ON_S, toS: STRIDE.toeOffS },
  { anchor: "heel-r", fromS: half, toS: round(half + HEEL_OFF_S, 4) },
  { anchor: "contact-r", fromS: round(half + BALL_ON_S, 4), toS: STRIDE.durationS },
  { anchor: "contact-r", fromS: 0, toS: round(STRIDE.toeOffS - half, 4) },
];
const toeOffR = round(STRIDE.toeOffS - half, 4);
const phaseAt = (timeS: number): number => (Math.abs(timeS - 0.09) < 1e-9 ? toeOffR : Math.abs(timeS - 0.54) < 1e-9 ? STRIDE.toeOffS : timeS);
clip.phases = clip.phases.map((phase: any) => ({ ...phase, fromS: phaseAt(phase.fromS), toS: phaseAt(phase.toS) }));
const title = (en: string, de: string) => ({ en, de });
clip.events = [
  { t: 0, kind: "contact-on", title: title("Left heel strike", "Linker Fersenkontakt"), target: "heel-l" },
  { t: toeOffR, kind: "contact-off", title: title("Right toe-off", "Rechter Abdruck"), target: "contact-r" },
  { t: BALL_ON_S, kind: "contact-on", title: title("Left foot flat", "Linker Fuß flach"), target: "contact-l" },
  { t: HEEL_OFF_S, kind: "contact-off", title: title("Left heel-off", "Linke Ferse hebt ab"), target: "heel-l" },
  { t: half, kind: "contact-on", title: title("Right heel strike", "Rechter Fersenkontakt"), target: "heel-r" },
  { t: STRIDE.toeOffS, kind: "contact-off", title: title("Left toe-off", "Linker Abdruck"), target: "contact-l" },
  { t: round(half + BALL_ON_S, 4), kind: "contact-on", title: title("Right foot flat", "Rechter Fuß flach"), target: "contact-r" },
  { t: round(half + HEEL_OFF_S, 4), kind: "contact-off", title: title("Right heel-off", "Rechte Ferse hebt ab"), target: "heel-r" },
];
clip.description = {
  en: "Steady walk at 1.1 m/s, 133 steps per minute, 0.5 m per step: feet planted without sliding, heel strike, flat foot, heel-off and push-off over the ball with a short double support; the stroller rolls level on four wheels that turn without slip (rear wheel one turn, front wheel two turns per stride), both hands stay on the push bar.",
  de: "Gleichmäßiges Gehen mit 1,1 m/s, 133 Schritten pro Minute, 0,5 m pro Schritt: Füße gleiten nicht, Fersenkontakt, flacher Fuß, Fersenablösung und Abdruck über den Ballen mit kurzem Doppelstütz; der Kinderwagen rollt waagrecht auf vier Rädern, die schlupffrei drehen (hinten eine, vorn zwei Umdrehungen pro Doppelschritt), beide Hände bleiben am Schiebebügel.",
};
clip.advanceM = STRIDE.strideM;
clip.advanceM = round(measure(asset, "push-walk").advanceM, 9);
const result = measure(asset, "push-walk", ["shank-l", "shank-r", "thigh-l", "foot-l", "toe-l", "upper-arm-r", "forearm-r", "stroller"]);
const wheels = [0, 0.3, 0.6, 0.9 - 1e-6].map((timeS) => {
  const state = evaluate(asset, { kind: "clip", clip: "push-walk", timeS } as any) as any;
  return `${timeS.toFixed(2)} s: rear ${(state.anchors["wheel-rear-l"].at.y * 1000).toFixed(2)} mm, front ${(state.anchors["wheel-front-l"].at.y * 1000).toFixed(2)} mm, ahead ${(state.anchors["wheel-rear-l"].at.x - state.root.x).toFixed(4)} m`;
});
console.log(`  wheel contacts above the ground at ${wheels.join("; ")}`);
writeTrial(base, asset, out, { members: ["poses"], clips: ["push-walk"] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
