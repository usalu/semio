/** 🚶️ The hand re-key of the walk of one person of the heel-to-toe family, as a trial copy and never a write of the catalog: `bun walker.ts <id> <catalog file> <out file>`.
 *
 * What was wrong in all of them: the pelvis was keyed at its highest (10 mm under standing height) at heel-off, when the hip is already 130 mm ahead of the ankle of the flat stance foot. The leg could not reach, so the knee was keyed straight for three keys and the pelvis left its path there by half a millimetre along and three millimetres down within 25 ms: 13 m/s² downwards, more than gravity, so the ball of the foot would have had to pull and the solve kept it without friction (100 to 580 N unbalanced just after heel-off of either foot).
 *
 * What is keyed now, per person with the numbers of its row in `WALKS`: the same cadence, stride and key times, the pelvis on one smooth path (lowest in double support, highest in mid-stance, fastest in double support) low enough for the stance knee to keep some flexion, each foot turning about its heel from strike to flat, flat, about its ball to toe-off, then swinging on a minimum-jerk path. Heel and ball are in contact together only while the foot is exactly flat. Trunk, arms, head and what is carried keep their keys. A finer key step (`STEP_S`, `KEYS`) adds keys between them that state what the clip showed there: the nurse, at 120 steps per minute, has 96 keys instead of 48 (with 48 the feet held on the check's grids but used all friction at two of 481 evenly spaced times, 4 N short); the others keep their 48.
 * @see ./gait.ts — the tools */
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { bodyOf, footing, legAngles, measure, read, round, writeTrial, type Angles, type Leg, type Stride } from "./gait.ts";

type Walk = { readonly clip: string; readonly stride: Stride; readonly ballOnS: number; readonly heelOffS: number; readonly stepS: number; readonly pelvis: { readonly meanM: number; readonly bobM: number; readonly highS: number; readonly swayM: number; readonly fastS: number }; readonly moved: Readonly<Record<string, number>>; readonly text: { readonly en: readonly (readonly [string, string])[]; readonly de: readonly (readonly [string, string])[] } };

const stroll = (strideM: number, size: number): Pick<Walk, "stride" | "ballOnS" | "heelOffS" | "stepS" | "pelvis" | "moved"> => ({
  stride: { durationS: 1.2, strideM, leadM: round(0.2 * size, 4), flatS: 0.125, riseS: 0.4, toeOffS: 0.75, strikeDeg: 12, pushDeg: 55, clearanceM: round(0.03 * size, 4), toeHoldS: 0.25 },
  ballOnS: 0.15,
  heelOffS: 0.375,
  stepS: Number(process.env.STEP_S ?? 0.025),
  pelvis: { meanM: round(-0.037 * size, 4), bobM: round(0.021 * size, 4), highS: 0.36, swayM: round(0.012 * size, 4), fastS: 0.075 },
  moved: { "0.144": 0.15, "0.372": 0.375, "0.744": 0.75, "0.972": 0.975 },
});
const SPEED_EN = ["at about 1.1 m/s (4 km/h)", "at 1.0 m/s (3.6 km/h)"] as const;
const SPEED_DE = ["mit etwa 1,1 m/s (4 km/h)", "mit 1,0 m/s (3,6 km/h)"] as const;
const IK_EN = ["two-link inverse kinematics of smooth foot paths", "inverse kinematics of smooth foot and pelvis paths"] as const;
const IK_DE = ["zweigliedriger inverser Kinematik glatter Fußbahnen", "inverser Kinematik glatter Fuß- und Beckenbahnen"] as const;
const WALKS: Readonly<Record<string, Walk>> = {
  "walking-commuter": { clip: "walk-cycle", ...stroll(1.2, 1), text: { en: [SPEED_EN, IK_EN], de: [SPEED_DE, IK_DE] } },
  "office-worker-carrying-laptop": { clip: "walk-cycle", ...stroll(1.23, 1.025), text: { en: [["at about 1.1 m/s (4 km/h)", "at 1.0 m/s (3.7 km/h)"], IK_EN], de: [["mit etwa 1,1 m/s (4 km/h)", "mit 1,0 m/s (3,7 km/h)"], IK_DE] } },
  "person-carrying-shopping-bags": { clip: "walk-cycle", ...stroll(1.2, 1), text: { en: [SPEED_EN], de: [SPEED_DE] } },
  "person-in-rain-poncho": { clip: "walk-in-rain", ...stroll(1.236, 1.03), text: { en: [], de: [] } },
  "person-in-winter-coat": { clip: "walk-hands-in-pockets", ...stroll(1.2, 1), text: { en: [], de: [] } },
  "person-with-arm-sling": { clip: "walk-cycle", ...stroll(1.2, 1), text: { en: [SPEED_EN, IK_EN], de: [SPEED_DE, IK_DE] } },
  "postal-carrier": { clip: "delivery-walk", ...stroll(1.2, 1), text: { en: [SPEED_EN], de: [SPEED_DE] } },
  "nurse-walking": {
    clip: "brisk-walk",
    stride: { durationS: 1, strideM: 1.2, leadM: 0.2, flatS: 0.104167, riseS: 0.333333, toeOffS: 0.625, strikeDeg: 12, pushDeg: 55, clearanceM: 0.03, toeHoldS: 0.208333 },
    ballOnS: 0.125,
    heelOffS: 0.3125,
    stepS: 1 / Number(process.env.KEYS ?? 96),
    pelvis: { meanM: -0.037, bobM: 0.021, highS: 0.3, swayM: 0.012, fastS: 0.0625 },
    moved: { "0.12": 0.125, "0.31": 0.3125, "0.62": 0.625, "0.81": 0.8125 },
    text: { en: [], de: [] },
  },
};
const [id, file, out] = process.argv.slice(2) as [string, string, string];
const walk = WALKS[id]!;
const STRIDE = walk.stride;
const base = read(file);
const asset = structuredClone(base.doc.asset);
const clip = asset.clips.find((c: any) => c.id === walk.clip);
const LEGS: readonly (Leg & { readonly phaseS: number })[] = [
  { thigh: "thigh-l", shank: "shank-l", foot: "foot-l", toe: "toe-l", heel: "heel-l", ball: "ball-l", phaseS: 0 },
  { thigh: "thigh-r", shank: "shank-r", foot: "foot-r", toe: "toe-r", heel: "heel-r", ball: "ball-r", phaseS: STRIDE.durationS / 2 },
];
const body = bodyOf(asset, "contact-left");
const anchorOf = (anchor: string) => asset.anchors.find((a: any) => a.id === anchor);
const heelToBall = { x: anchorOf("ball-l").x - anchorOf("heel-l").x, y: anchorOf("ball-l").y - anchorOf("heel-l").y };
const flatDeg = (-Math.atan2(heelToBall.y, heelToBall.x) * 180) / Math.PI;
const turn = (timeS: number, zeroS: number): number => (4 * Math.PI * (timeS - zeroS)) / STRIDE.durationS;
const pelvisY = (timeS: number): number => walk.pelvis.meanM + walk.pelvis.bobM * Math.cos(turn(timeS, walk.pelvis.highS));
const pelvisX = (timeS: number): number => (STRIDE.strideM * timeS) / STRIDE.durationS + walk.pelvis.swayM * (Math.sin(turn(timeS, walk.pelvis.fastS)) - Math.sin(turn(0, walk.pelvis.fastS)));
const was = structuredClone(clip);
const carried = Object.keys(was.keys[0].bones).filter((bone) => !LEGS.some((leg) => [leg.thigh, leg.shank, leg.foot, leg.toe].includes(bone)));
const guesses: Angles[] = LEGS.map((leg) => ({ [leg.thigh]: was.keys[0].bones[leg.thigh].angleDeg, [leg.shank]: Math.min(was.keys[0].bones[leg.shank].angleDeg, -10), [leg.foot]: was.keys[0].bones[leg.foot].angleDeg }));
clip.keys = Array.from({ length: Math.round(STRIDE.durationS / walk.stepS) }, (_, k) => round(k * walk.stepS, 6)).map((t) => {
  const key = was.keys.find((k: any) => Math.abs(k.t - t) < 1e-6) ?? { t, pose: "contact-left", ease: "smooth", bones: Object.fromEntries(carried.map((bone) => [bone, { angleDeg: round(sampleClip(base.doc.asset, was, t).offsets[bone]!.angleDeg, 4) }])) };
  const root = { x: pelvisX(t), y: pelvisY(t) };
  const bones = { ...key.bones };
  LEGS.forEach((leg, i) => {
    const angles = legAngles(body, leg, footing(STRIDE, leg.phaseS, t, flatDeg, heelToBall), root, guesses[i]!);
    guesses[i] = { [leg.thigh]: angles[leg.thigh]!, [leg.shank]: angles[leg.shank]!, [leg.foot]: angles[leg.foot]! };
    for (const bone of [leg.thigh, leg.shank, leg.foot, leg.toe]) bones[bone] = { angleDeg: angles[bone] };
  });
  return { ...key, bones };
});
const half = STRIDE.durationS / 2;
clip.contacts = [
  { anchor: "heel-l", fromS: 0, toS: walk.heelOffS },
  { anchor: "ball-l", fromS: walk.ballOnS, toS: STRIDE.toeOffS },
  { anchor: "heel-r", fromS: half, toS: round(half + walk.heelOffS) },
  { anchor: "ball-r", fromS: STRIDE.toeOffS, toS: STRIDE.durationS },
  { anchor: "ball-r", fromS: 0, toS: walk.ballOnS },
];
const at = (t: number): number => walk.moved[String(t)] ?? t;
clip.phases = clip.phases.map((phase: any) => ({ ...phase, fromS: at(phase.fromS), toS: at(phase.toS) }));
clip.events = clip.events.map((event: any) => ({ ...event, t: at(event.t) }));
for (const language of ["en", "de"] as const)
  for (const [from, to] of walk.text[language]) {
    if (!clip.description[language].includes(from)) throw new Error(`${id}: the ${language} description has no "${from}"`);
    clip.description[language] = clip.description[language].replace(from, to);
  }
clip.advanceM = STRIDE.strideM;
clip.advanceM = round(measure(asset, walk.clip).advanceM, 9);
const result = measure(asset, walk.clip, ["shank-l", "shank-r", "thigh-l", "foot-l", "toe-l"]);
writeTrial(base, asset, out, { members: [], clips: [walk.clip] });
console.log(`${clip.description.en}\n${clip.description.de}\ntrial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
