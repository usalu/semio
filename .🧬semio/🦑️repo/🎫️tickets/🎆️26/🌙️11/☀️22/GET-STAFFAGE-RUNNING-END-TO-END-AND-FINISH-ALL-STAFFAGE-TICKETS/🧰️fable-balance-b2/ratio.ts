/** ⚖️ A diagnosis, never a write: `bun ratio.ts <file.json> <clip id>` samples the clip every 1/480 s, solves its structure as the check CLI does and prints the largest horizontal inertial force over the summed normal force of the active contacts with its time (the figure the report of lane fable-balance-b calls the tightest), and the range of the angle of every bone named after the clip id.
 * @see ../🧰️fable-balance-b/lab.ts — the bench that prints the same ratio for a recipe */
import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { sampleClip } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";

const [file, clipId, ...bones] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const clip = asset.clips.find((c: any) => c.id === clipId);
let peak = { use: 0, t: 0 };
const spans = bones.map(() => [Infinity, -Infinity]);
const count = Math.round(clip.durationS * 480);
for (let i = 0; i <= count; i++) {
  const t = Math.min(clip.durationS, i / 480);
  const s = solveStructure(evaluate(asset, { kind: "clip", clip: clipId, timeS: t } as any) as any) as any;
  const fx = Math.abs(s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0));
  const n = s.reactions.filter((r: any) => r.active).reduce((sum: number, r: any) => sum + Math.max(0, r.fyN), 0);
  if (n > 0 && fx / n > peak.use) peak = { use: fx / n, t };
  const offsets = (sampleClip(asset, clip, t) as any).offsets;
  bones.forEach((bone, k) => (spans[k] = [Math.min(spans[k]![0]!, offsets[bone].angleDeg), Math.max(spans[k]![1]!, offsets[bone].angleDeg)]));
}
console.log(`${asset.id} ${clipId}: largest horizontal inertia over the summed normal force ${peak.use.toFixed(3)} at ${peak.t.toFixed(4)} s${bones.map((bone, k) => `; ${bone} ${spans[k]![0]!.toFixed(2)}° to ${spans[k]![1]!.toFixed(2)}°`).join("")}`);
