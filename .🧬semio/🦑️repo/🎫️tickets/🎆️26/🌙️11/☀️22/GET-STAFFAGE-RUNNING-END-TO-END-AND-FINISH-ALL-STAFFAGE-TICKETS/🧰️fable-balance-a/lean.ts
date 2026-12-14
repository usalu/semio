/** 🛴️ An attempt at the sideways balance of the rider's clip `kick-start` that is NOT landed (it brings the centre of mass over the tyres, but the moments of the moving trunk and legs still exceed what the tyres take: 41 of 491 states unbalanced, up to 46 N·m while the lean comes in and 76 N·m about the vertical at the first push); kept as the starting point of a moment lane. A trial copy and never a write of the catalog: `bun lean.ts <catalog file> <out file>`.
 *
 * What was wrong: the scooter stands on two tyres in one line. While the kicking foot is beside the deck and in the air (0.8 to 1.15 s and from 1.9 s on) the leg hangs out to the side and the centre of mass leaves that line by up to 9 mm, more than the tyres take as a moment (2 to 30 N·m unbalanced about the rolling direction).
 *
 * What is keyed now: on every key at which the kicking foot is in the air the trunk leans sideways (`torso.abductionDeg`, a fraction of a degree) by exactly what brings the centre of mass over the line of the tyres. Before the foot leaves the ground the lean comes in on a minimum-jerk clock from `LEAN.fromS` (the rider shifts the weight onto the scooter, then lifts the foot); while the foot stands on the road in the kick the lean runs evenly from its value at the landing to its value at the lift-off.
 * @see ./splice.ts — the spliced copy */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { measure, minJerk, round } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { readBase, writeSpliced } from "./splice.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const ID = "kick-start";
const clip = asset.clips.find((c: any) => c.id === ID);
const LEAN = { bone: "torso", fromS: 0.4, feet: ["heel-r", "ball-r"], line: "contact-r" };
const standing = (t: number): boolean => clip.contacts.some((span: any) => LEAN.feet.includes(span.anchor) && t >= span.fromS - 1e-9 && t < span.toS - 1e-9);
const withLean = (key: any, deg: number): void => {
  key.bones = { ...key.bones, [LEAN.bone]: { ...key.bones?.[LEAN.bone], abductionDeg: round(deg, 5) } };
};
const offLine = (index: number, deg: number): number => {
  const keys = clip.keys.map((key: any, i: number) => (i === index ? { ...key, bones: { ...key.bones, [LEAN.bone]: { ...key.bones?.[LEAN.bone], abductionDeg: deg } } } : key));
  const s = solveStructure(evaluate({ ...asset, clips: asset.clips.map((c: any) => (c.id === ID ? { ...clip, keys } : c)) }, { kind: "clip", clip: ID, timeS: clip.keys[index].t } as any) as any) as any;
  return s.centreOfMass.z - s.reactions.find((r: any) => r.anchor === LEAN.line).z;
};
const lean: (number | undefined)[] = clip.keys.map((key: any, index: number) => {
  if (standing(key.t)) return undefined;
  let [a, za, deg, left] = [0, offLine(index, 0), 1, offLine(index, 1)];
  for (let step = 0; step < 8 && Math.abs(left) > 1e-8; step++) {
    const next = deg - (left * (deg - a)) / (left - za);
    [a, za, deg] = [deg, left, next];
    left = offLine(index, deg);
  }
  if (Math.abs(left) > 1e-7) throw new Error(`the lean at ${key.t} leaves ${left} m`);
  return deg;
});
const firstAir = lean.findIndex((deg) => deg !== undefined);
let [most, shifted] = [0, 0];
clip.keys.forEach((key: any, index: number) => {
  let deg = lean[index];
  if (deg === undefined) {
    const before = lean.findLastIndex((value, i) => i < index && value !== undefined);
    const after = lean.findIndex((value, i) => i > index && value !== undefined);
    if (before < 0) deg = key.t <= LEAN.fromS ? 0 : lean[firstAir]! * minJerk((key.t - LEAN.fromS) / (clip.keys[firstAir].t - LEAN.fromS));
    else deg = lean[before]! + ((lean[after]! - lean[before]!) * (key.t - clip.keys[before].t)) / (clip.keys[after].t - clip.keys[before].t);
  } else shifted = Math.max(shifted, Math.abs(offLine(index, 0)));
  most = Math.max(most, Math.abs(deg));
  if (Math.abs(deg) > 1e-6) withLean(key, deg);
});
console.log(`largest lean ${most.toFixed(3)}°; the centre of mass was up to ${(shifted * 1000).toFixed(2)} mm off the line of the tyres with the foot in the air`);
const result = measure(asset, ID);
writeSpliced(base, asset, out, { clips: [ID] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
