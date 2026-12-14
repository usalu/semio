/** 📦️ The hand re-key of the start of the worker's clip `set-down`, as a trial copy and never a write of the catalog: `bun set-down.ts <catalog file> <out file>` (the file it reads is the trial copy of `worker-carrying-box.ts` when the walk is re-keyed first).
 *
 * What was wrong: the squat began at its full speed. The first key interval already covered a nineteenth of the first 1.1 s, so the body with the 20 kg carton was set in motion within the first sample: 1.2 kN along the ground at 0 s, 408 N more than the four contacts hold by friction.
 *
 * What is keyed now: the same path through the same poses, but the first `easeS` are run on a bent clock, `easeS · (6u³ − 8u⁴ + 3u⁵)` with u the share of `easeS` that has passed: the clock starts with no speed and no acceleration and meets the plain clock at `easeS` with its speed and no acceleration. Every key before `easeS` states what the clip showed at the bent time. The last `easeS` before the carton touches the floor (2.2 s) run on the same clock mirrored, so the carton arrives with no speed instead of being stopped within one key interval (up to 85 N short of friction between the check's instants). The keys between are untouched.
 * @see ./ik.ts — the placement tools */
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { measure } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { state, type Offsets } from "./ik.ts";

import { readBase, writeSpliced } from "./splice.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const clip = asset.clips.find((c: any) => c.id === "set-down");
const was = base.doc.asset.clips.find((c: any) => c.id === "set-down");
const EASE_S = Number(process.env.EASE_S ?? 0.6);
const bent = (t: number): number => {
  const u = t / EASE_S;
  return EASE_S * (6 * u ** 3 - 8 * u ** 4 + 3 * u ** 5);
};
const stated = [...new Set<string>(was.keys.flatMap((key: any) => Object.keys(key.bones ?? {})))];
const DOWN_S = clip.contacts.find((span: any) => span.anchor === "box-base").fromS;
for (const key of clip.keys) {
  if (key.t > 0 && key.t < EASE_S) state(asset, key, sampleClip(base.doc.asset, was, bent(key.t)).offsets as Offsets, stated);
  if (key.t > DOWN_S - EASE_S && key.t < DOWN_S) state(asset, key, sampleClip(base.doc.asset, was, DOWN_S - bent(DOWN_S - key.t)).offsets as Offsets, stated);
}
const result = measure(asset, "set-down", ["thigh-l", "shank-l", "torso"]);
writeSpliced(base, asset, out, { clips: ["set-down"] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);
