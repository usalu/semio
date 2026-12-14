/** 🥾️ The hand re-key of the hiker's clip `uphill-walk`, as a trial copy and never a write of the catalog: `bun hiker-with-trekking-poles.ts <catalog file> <out file>`.
 *
 * What was wrong: the climb is shown on level ground, so the pelvis has to give back in every step the 61 mm it gains. It rose slowly through the stance and fell all at once before the next heel strike, 63 mm in 0.15 s with up to 12 m/s² downwards: more than free fall, so the standing ball and the planted pole would have had to pull (124 and 315 N unbalanced at 0.537 and 0.575 s of either step). The ball of the leading foot dipped 0.25 mm under the ground right when its contact began (0.138 s), which threw the body up within one sample (14 N). And with 36 keys 38 ms apart a standing foot wandered up to 1.4 mm between two keys.
 *
 * What is keyed now, with the numbers of `STRIDE` and `PELVIS`: 108 keys 12.8 ms apart and the closing key. The pelvis runs on one smooth path: the same lowest and highest height as before, lowest at the heel strikes, where the clip had it, and highest in single support (largest acceleration 2.5 m/s²), 12 mm ahead and behind its mean, fastest in double support. Both legs are solved from it to planted feet with the times the clip had: heel strike 3° toe-up, flat from 0.128 s, the ball in contact from 0.153 s (together with the pole), heel-off at 0.434 s instead of 0.469 s (the ankle of the standing foot would have had to bend past its 38° otherwise), the heel striking 50 mm closer to the pelvis than before (the swinging foot reaches its place before the pelvis is over it and was out of reach), push-off over the ball to toe-off at 0.883 s, swing on a minimum-jerk path with 120 mm lift of the ball (the clip showed 154 mm; with that and 8° toe-up the swinging leg whipped with 230 N more than the standing ball and the pole hold). The pole tips keep the places and heights the clip showed, a planted tip exactly its place, and both arms (upper arm, forearm) are solved to them. Trunk, head and hands state what the clip showed.
 * @see ./walk.ts — the step
 * @see ./ik.ts — the placement tools */
import { measure, round, type Stride } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { place, sampledKey, state, world, type Offsets } from "./ik.ts";
import { readBase, writeSpliced } from "./splice.ts";
import { placeLegs, type WalkLeg } from "./walk.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const ID = "uphill-walk";
const clip = asset.clips.find((c: any) => c.id === ID);
const was = base.doc.asset.clips.find((c: any) => c.id === ID);
const D = clip.durationS;
const COUNT = 108;
const KEY_S = D / COUNT;
const LAND = { wasS: 0.138, onS: round(12 * KEY_S) };
const RISE = { wasS: 0.4692, offS: round(Number(process.env.RISE_KEYS ?? 34) * KEY_S) };
const LEGS: readonly WalkLeg[] = [
  { thigh: "thigh-l", shank: "shank-l", foot: "foot-l", heel: "heel-l", ball: "ball-l", phaseS: 0 },
  { thigh: "thigh-r", shank: "shank-r", foot: "foot-r", heel: "heel-r", ball: "ball-r", phaseS: D / 2 },
];
const POLES = [
  { bones: ["arm-l", "forearm-l"], tip: "pole-tip-l" },
  { bones: ["arm-r", "forearm-r"], tip: "pole-tip-r" },
];
const heights = Array.from({ length: COUNT }, (_, k) => world(base.doc.asset, ID, k * KEY_S));
const [low, high] = [Math.min(...heights.map((at) => at.root.y)), Math.max(...heights.map((at) => at.root.y))];
const lifted = Math.max(...heights.filter((at) => !at.contacts.includes("ball-r")).map((at) => at.anchor("ball-r").y));
const STRIDE: Stride = { durationS: D, strideM: was.advanceM, leadM: round(heights[0]!.anchor("heel-l").x - heights[0]!.root.x + Number(process.env.LEAD_M ?? -0.05), 6), flatS: 10 * KEY_S, riseS: RISE.offS, toeOffS: 0.8832, strikeDeg: Number(process.env.STRIKE_DEG ?? 3), pushDeg: Number(process.env.PUSH_DEG ?? 30), clearanceM: Math.min(round(lifted, 4), Number(process.env.CLEAR_M ?? 0.12)), toeHoldS: 0.2 };
const PELVIS = { meanM: (low + high) / 2, bobM: (high - low) / 2, highS: D / 4, swayM: 0.012, fastS: (STRIDE.toeOffS - D / 2) / 2 };
const turn = (t: number, zeroS: number): number => (4 * Math.PI * (t - zeroS)) / D;
const pelvis = (t: number) => ({ x: (STRIDE.strideM * t) / D + PELVIS.swayM * (Math.sin(turn(t, PELVIS.fastS)) - Math.sin(turn(0, PELVIS.fastS))), y: PELVIS.meanM + PELVIS.bobM * Math.cos(turn(t, PELVIS.highS)) });
console.log(`pelvis between ${(low * 1000).toFixed(2)} and ${(high * 1000).toFixed(2)} mm, largest acceleration ${(PELVIS.bobM * ((4 * Math.PI) / D) ** 2).toFixed(2)} m/s²; heel strikes ${STRIDE.leadM} m ahead of the pelvis; ball lifted ${STRIDE.clearanceM} m in swing`);
const moved = (t: number): number => {
  for (const { wasS, toS } of [{ wasS: LAND.wasS, toS: LAND.onS }, { wasS: RISE.wasS, toS: RISE.offS }])
    for (const half of [0, D / 2]) if (Math.abs(t - wasS - half) < 1e-9) return round(toS + half);
  return t;
};
clip.contacts = clip.contacts.map((span: any) => ({ ...span, fromS: moved(span.fromS), toS: moved(span.toS) }));
clip.events = clip.events.map((event: any) => ({ ...event, t: moved(event.t) })).sort((a: any, b: any) => a.t - b.t);
const planted = (tip: string, t: number): number | undefined => {
  const span = clip.contacts.find((c: any) => c.anchor === tip && t >= c.fromS - 1e-9 && t <= c.toS + 1e-9);
  return span === undefined ? undefined : world(base.doc.asset, ID, span.fromS).anchor(tip).x;
};
const MOVED = [...LEGS.flatMap((leg) => [leg.thigh, leg.shank, leg.foot]), ...POLES.flatMap((pole) => pole.bones)];
let solved: Offsets = {};
clip.keys = Array.from({ length: COUNT }, (_, k) => {
  const t = round(k * KEY_S);
  const key = sampledKey(base.doc.asset, was, t);
  const old = world(base.doc.asset, ID, t);
  const root = pelvis(t);
  let offsets: Offsets = { ...(Object.fromEntries(asset.rig.bones.map((bone: any) => [bone.id, { ...asset.poses.find((p: any) => p.id === key.pose).bones[bone.id], ...key.bones[bone.id] }])) as Offsets), ...solved };
  offsets = placeLegs(asset, offsets, LEGS, STRIDE, t, (at) => ({ x: at.x - root.x, y: at.y - root.y }));
  for (const pole of POLES) {
    const at = old.anchor(pole.tip);
    const x = planted(pole.tip, t) ?? at.x;
    offsets = place(asset, offsets, pole.bones, (body) => [body.anchor(pole.tip).x - (x - root.x), body.anchor(pole.tip).y - (at.y - root.y)], `${pole.tip} at ${t}`);
  }
  solved = Object.fromEntries(MOVED.map((bone) => [bone, offsets[bone]!]));
  state(asset, key, offsets, MOVED);
  return key;
});
clip.keys.push({ ...structuredClone(clip.keys[0]), t: D });
clip.advanceM = round(measure(asset, ID).advanceM, 9);
const result = measure(asset, ID, ["thigh-l", "shank-l", "foot-l", "arm-r", "forearm-r"]);
writeSpliced(base, asset, out, { clips: [ID] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
